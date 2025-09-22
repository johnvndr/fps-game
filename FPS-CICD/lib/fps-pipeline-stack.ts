import * as cdk from 'aws-cdk-lib';
import * as codepipeline from 'aws-cdk-lib/aws-codepipeline';
import * as codepipelineActions from 'aws-cdk-lib/aws-codepipeline-actions';
import * as codebuild from 'aws-cdk-lib/aws-codebuild';
import * as s3 from 'aws-cdk-lib/aws-s3';
import * as iam from 'aws-cdk-lib/aws-iam';
import * as ecr from 'aws-cdk-lib/aws-ecr';
import * as ecs from 'aws-cdk-lib/aws-ecs';
import { Construct } from 'constructs';
import { FPSNetcodeStack } from './fps-netcode-stack';
import { FPSMatchmakingStack } from './fps-matchmaking-stack';
import { FPSDatabaseStack } from './fps-database-stack';
import { FPSAuthStack } from './fps-auth-stack';

interface FPSPipelineStackProps extends cdk.StackProps {
  netcodeStack: FPSNetcodeStack;
  matchmakingStack: FPSMatchmakingStack;
  databaseStack: FPSDatabaseStack;
  authStack: FPSAuthStack;
}

export class FPSPipelineStack extends cdk.Stack {
  constructor(scope: Construct, id: string, props: FPSPipelineStackProps) {
    super(scope, id, props);

    // S3 bucket for artifacts
    const artifactsBucket = new s3.Bucket(this, 'PipelineArtifacts', {
      bucketName: `fps-pipeline-artifacts-${this.account}-${this.region}`,
      removalPolicy: cdk.RemovalPolicy.DESTROY,
      autoDeleteObjects: true,
    });

    // CodeBuild role
    const codeBuildRole = new iam.Role(this, 'CodeBuildRole', {
      assumedBy: new iam.ServicePrincipal('codebuild.amazonaws.com'),
      managedPolicies: [
        iam.ManagedPolicy.fromAwsManagedPolicyName('AWSCodeBuildDeveloperAccess'),
      ],
    });

    // Grant ECR permissions
    codeBuildRole.addToPolicy(new iam.PolicyStatement({
      effect: iam.Effect.ALLOW,
      actions: [
        'ecr:BatchCheckLayerAvailability',
        'ecr:GetDownloadUrlForLayer',
        'ecr:BatchGetImage',
        'ecr:GetAuthorizationToken',
        'ecr:PutImage',
        'ecr:InitiateLayerUpload',
        'ecr:UploadLayerPart',
        'ecr:CompleteLayerUpload',
      ],
      resources: ['*'],
    }));

    // Grant ECS permissions
    codeBuildRole.addToPolicy(new iam.PolicyStatement({
      effect: iam.Effect.ALLOW,
      actions: [
        'ecs:UpdateService',
        'ecs:DescribeServices',
        'ecs:DescribeTaskDefinition',
        'ecs:RegisterTaskDefinition',
      ],
      resources: ['*'],
    }));

    // CodeBuild project for Rust services
    const rustBuildProject = new codebuild.Project(this, 'RustBuildProject', {
      projectName: 'fps-rust-build',
      role: codeBuildRole,
      environment: {
        buildImage: codebuild.LinuxBuildImage.STANDARD_7_0,
        privileged: true, // Required for Docker
        computeType: codebuild.ComputeType.MEDIUM,
      },
      buildSpec: codebuild.BuildSpec.fromObject({
        version: '0.2',
        phases: {
          pre_build: {
            commands: [
              'echo Logging in to Amazon ECR...',
              'aws ecr get-login-password --region $AWS_DEFAULT_REGION | docker login --username AWS --password-stdin $AWS_ACCOUNT_ID.dkr.ecr.$AWS_DEFAULT_REGION.amazonaws.com',
              'echo Installing Rust...',
              'curl --proto "=https" --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y',
              'source ~/.cargo/env',
              'rustup target add x86_64-unknown-linux-musl',
              'echo Installing cargo-lambda...',
              'pip3 install cargo-lambda',
            ],
          },
          build: {
            commands: [
              'echo Build started on `date`',
              
              // Build Netcode
              'echo Building FPS Netcode...',
              'cd FPS',
              'cargo build --release --target x86_64-unknown-linux-musl',
              'docker build -t fps-netcode .',
              'docker tag fps-netcode:latest $AWS_ACCOUNT_ID.dkr.ecr.$AWS_DEFAULT_REGION.amazonaws.com/fps-netcode:latest',
              'docker push $AWS_ACCOUNT_ID.dkr.ecr.$AWS_DEFAULT_REGION.amazonaws.com/fps-netcode:latest',
              'cd ..',
              
              // Build Database Lambda
              'echo Building Database Lambda...',
              'cd FPS-Database',
              'cargo lambda build --release',
              'cd ..',
              
              // Build Auth Lambda
              'echo Building Auth Lambda...',
              'cd FPS-Auth',
              'cargo lambda build --release',
              'cd ..',
              
              // Build Matchmaking Lambda
              'echo Building Matchmaking Lambda...',
              'cd FPS-Matchmaking',
              'cargo lambda build --release',
              'cd ..',
            ],
          },
          post_build: {
            commands: [
              'echo Build completed on `date`',
              'echo Updating ECS service...',
              `aws ecs update-service --cluster ${props.netcodeStack.cluster.clusterName} --service ${props.netcodeStack.service.serviceName} --force-new-deployment`,
            ],
          },
        },
        artifacts: {
          files: [
            'FPS-Database/target/lambda/**/*',
            'FPS-Auth/target/lambda/**/*',
            'FPS-Matchmaking/target/lambda/**/*',
          ],
        },
      }),
    });

    // CodeBuild project for CDK deployment
    const cdkDeployProject = new codebuild.Project(this, 'CDKDeployProject', {
      projectName: 'fps-cdk-deploy',
      role: codeBuildRole,
      environment: {
        buildImage: codebuild.LinuxBuildImage.STANDARD_7_0,
        computeType: codebuild.ComputeType.MEDIUM,
      },
      buildSpec: codebuild.BuildSpec.fromObject({
        version: '0.2',
        phases: {
          pre_build: {
            commands: [
              'echo Installing dependencies...',
              'npm install -g aws-cdk',
              'cd FPS-CICD',
              'npm install',
            ],
          },
          build: {
            commands: [
              'echo Deploying CDK stacks...',
              'npm run build',
              'cdk deploy --all --require-approval never',
            ],
          },
        },
      }),
    });

    // Grant CDK deployment permissions
    cdkDeployProject.addToRolePolicy(new iam.PolicyStatement({
      effect: iam.Effect.ALLOW,
      actions: ['*'],
      resources: ['*'],
    }));

    // Pipeline
    const sourceOutput = new codepipeline.Artifact();
    const buildOutput = new codepipeline.Artifact();

    const pipeline = new codepipeline.Pipeline(this, 'FPSPipeline', {
      pipelineName: 'fps-game-pipeline',
      artifactBucket: artifactsBucket,
      stages: [
        {
          stageName: 'Source',
          actions: [
            new codepipelineActions.GitHubSourceAction({
              actionName: 'GitHub_Source',
              owner: 'your-github-username',
              repo: 'fps-game',
              branch: 'main',
              oauthToken: cdk.SecretValue.secretsManager('github-token'),
              output: sourceOutput,
            }),
          ],
        },
        {
          stageName: 'Build',
          actions: [
            new codepipelineActions.CodeBuildAction({
              actionName: 'Build_Rust_Services',
              project: rustBuildProject,
              input: sourceOutput,
              outputs: [buildOutput],
            }),
          ],
        },
        {
          stageName: 'Deploy',
          actions: [
            new codepipelineActions.CodeBuildAction({
              actionName: 'Deploy_CDK',
              project: cdkDeployProject,
              input: sourceOutput,
              runOrder: 1,
            }),
          ],
        },
      ],
    });

    // Outputs
    new cdk.CfnOutput(this, 'PipelineName', {
      value: pipeline.pipelineName,
      description: 'CodePipeline name',
    });

    new cdk.CfnOutput(this, 'ArtifactsBucket', {
      value: artifactsBucket.bucketName,
      description: 'S3 bucket for pipeline artifacts',
    });
  }
}