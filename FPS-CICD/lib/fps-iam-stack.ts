import * as cdk from 'aws-cdk-lib';
import * as iam from 'aws-cdk-lib/aws-iam';
import * as dynamodb from 'aws-cdk-lib/aws-dynamodb';
import * as secretsmanager from 'aws-cdk-lib/aws-secretsmanager';
import { Construct } from 'constructs';

interface FPSIAMStackProps extends cdk.StackProps {
  gameDataTable: dynamodb.Table;
  jwtSecret: secretsmanager.Secret;
}

export class FPSIAMStack extends cdk.Stack {
  public readonly gameServerRole: iam.Role;
  public readonly lambdaExecutionRole: iam.Role;
  public readonly crossServiceRole: iam.Role;

  constructor(scope: Construct, id: string, props: FPSIAMStackProps) {
    super(scope, id, props);

    // Game Server ECS Task Role
    this.gameServerRole = new iam.Role(this, 'GameServerRole', {
      assumedBy: new iam.ServicePrincipal('ecs-tasks.amazonaws.com'),
      description: 'Role for FPS game server ECS tasks',
    });

    // Allow game server to call APIs
    this.gameServerRole.addToPolicy(new iam.PolicyStatement({
      effect: iam.Effect.ALLOW,
      actions: [
        'execute-api:Invoke',
      ],
      resources: [
        `arn:aws:execute-api:${this.region}:${this.account}:*/*/POST/auth/*`,
        `arn:aws:execute-api:${this.region}:${this.account}:*/*/GET/players/*`,
        `arn:aws:execute-api:${this.region}:${this.account}:*/*/POST/players/*`,
        `arn:aws:execute-api:${this.region}:${this.account}:*/*/POST/matches`,
      ],
    }));

    // Allow game server to read configuration
    this.gameServerRole.addToPolicy(new iam.PolicyStatement({
      effect: iam.Effect.ALLOW,
      actions: [
        'ssm:GetParameter',
        'ssm:GetParameters',
        'ssm:GetParametersByPath',
      ],
      resources: [
        `arn:aws:ssm:${this.region}:${this.account}:parameter/fps/*`,
      ],
    }));

    // Enhanced Lambda Execution Role
    this.lambdaExecutionRole = new iam.Role(this, 'LambdaExecutionRole', {
      assumedBy: new iam.ServicePrincipal('lambda.amazonaws.com'),
      description: 'Enhanced role for all FPS Lambda functions',
      managedPolicies: [
        iam.ManagedPolicy.fromAwsManagedPolicyName('service-role/AWSLambdaBasicExecutionRole'),
        iam.ManagedPolicy.fromAwsManagedPolicyName('service-role/AWSLambdaVPCAccessExecutionRole'),
      ],
    });

    // DynamoDB permissions
    props.gameDataTable.grantReadWriteData(this.lambdaExecutionRole);

    // Secrets Manager permissions
    props.jwtSecret.grantRead(this.lambdaExecutionRole);

    // Allow Lambda to call other APIs
    this.lambdaExecutionRole.addToPolicy(new iam.PolicyStatement({
      effect: iam.Effect.ALLOW,
      actions: [
        'execute-api:Invoke',
      ],
      resources: [
        `arn:aws:execute-api:${this.region}:${this.account}:*/*/*`,
      ],
    }));

    // Cross-Service Communication Role
    this.crossServiceRole = new iam.Role(this, 'CrossServiceRole', {
      assumedBy: new iam.CompositePrincipal(
        new iam.ServicePrincipal('lambda.amazonaws.com'),
        new iam.ServicePrincipal('ecs-tasks.amazonaws.com'),
      ),
      description: 'Role for cross-service communication',
    });

    // Allow services to communicate with each other
    this.crossServiceRole.addToPolicy(new iam.PolicyStatement({
      effect: iam.Effect.ALLOW,
      actions: [
        // API Gateway
        'execute-api:Invoke',
        // DynamoDB
        'dynamodb:GetItem',
        'dynamodb:PutItem',
        'dynamodb:UpdateItem',
        'dynamodb:DeleteItem',
        'dynamodb:Query',
        'dynamodb:Scan',
        // Secrets Manager
        'secretsmanager:GetSecretValue',
        // Systems Manager
        'ssm:GetParameter',
        'ssm:GetParameters',
        // CloudWatch
        'logs:CreateLogGroup',
        'logs:CreateLogStream',
        'logs:PutLogEvents',
        // ECS
        'ecs:DescribeServices',
        'ecs:UpdateService',
        // ElastiCache
        'elasticache:DescribeReplicationGroups',
      ],
      resources: ['*'],
    }));

    // Service-specific policies
    const authServicePolicy = new iam.ManagedPolicy(this, 'AuthServicePolicy', {
      description: 'Policy for authentication service',
      statements: [
        new iam.PolicyStatement({
          effect: iam.Effect.ALLOW,
          actions: [
            'dynamodb:GetItem',
            'dynamodb:PutItem',
            'dynamodb:UpdateItem',
            'dynamodb:Query',
          ],
          resources: [props.gameDataTable.tableArn],
          conditions: {
            'ForAllValues:StringLike': {
              'dynamodb:LeadingKeys': ['AUTH#*', 'EMAIL#*', 'USERNAME#*'],
            },
          },
        }),
      ],
    });

    const matchmakingServicePolicy = new iam.ManagedPolicy(this, 'MatchmakingServicePolicy', {
      description: 'Policy for matchmaking service',
      statements: [
        new iam.PolicyStatement({
          effect: iam.Effect.ALLOW,
          actions: [
            'execute-api:Invoke',
          ],
          resources: [
            `arn:aws:execute-api:${this.region}:${this.account}:*/*/GET/players/*`,
            `arn:aws:execute-api:${this.region}:${this.account}:*/*/POST/auth/validate`,
          ],
        }),
      ],
    });

    const databaseServicePolicy = new iam.ManagedPolicy(this, 'DatabaseServicePolicy', {
      description: 'Policy for database service',
      statements: [
        new iam.PolicyStatement({
          effect: iam.Effect.ALLOW,
          actions: [
            'dynamodb:*',
          ],
          resources: [
            props.gameDataTable.tableArn,
            `${props.gameDataTable.tableArn}/index/*`,
          ],
        }),
      ],
    });

    // API Gateway execution role
    const apiGatewayRole = new iam.Role(this, 'ApiGatewayRole', {
      assumedBy: new iam.ServicePrincipal('apigateway.amazonaws.com'),
      description: 'Role for API Gateway to invoke Lambda functions',
    });

    apiGatewayRole.addToPolicy(new iam.PolicyStatement({
      effect: iam.Effect.ALLOW,
      actions: [
        'lambda:InvokeFunction',
      ],
      resources: [
        `arn:aws:lambda:${this.region}:${this.account}:function:*`,
      ],
    }));

    // CodePipeline service role
    const codePipelineRole = new iam.Role(this, 'CodePipelineRole', {
      assumedBy: new iam.ServicePrincipal('codepipeline.amazonaws.com'),
      description: 'Role for CodePipeline',
    });

    codePipelineRole.addToPolicy(new iam.PolicyStatement({
      effect: iam.Effect.ALLOW,
      actions: [
        's3:GetBucketVersioning',
        's3:GetObject',
        's3:GetObjectVersion',
        's3:PutObject',
        'codebuild:BatchGetBuilds',
        'codebuild:StartBuild',
        'cloudformation:*',
        'iam:PassRole',
      ],
      resources: ['*'],
    }));

    // Outputs
    new cdk.CfnOutput(this, 'GameServerRoleArn', {
      value: this.gameServerRole.roleArn,
      description: 'ARN of the game server ECS task role',
    });

    new cdk.CfnOutput(this, 'LambdaExecutionRoleArn', {
      value: this.lambdaExecutionRole.roleArn,
      description: 'ARN of the Lambda execution role',
    });

    new cdk.CfnOutput(this, 'CrossServiceRoleArn', {
      value: this.crossServiceRole.roleArn,
      description: 'ARN of the cross-service communication role',
    });
  }
}