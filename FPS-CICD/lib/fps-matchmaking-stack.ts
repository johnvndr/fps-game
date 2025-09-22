import * as cdk from 'aws-cdk-lib';
import * as lambda from 'aws-cdk-lib/aws-lambda';
import * as apigateway from 'aws-cdk-lib/aws-apigateway';
import * as elasticache from 'aws-cdk-lib/aws-elasticache';
import * as ec2 from 'aws-cdk-lib/aws-ec2';
import * as iam from 'aws-cdk-lib/aws-iam';
import { Construct } from 'constructs';

interface FPSMatchmakingStackProps extends cdk.StackProps {
  lambdaRole?: iam.Role;
}

export class FPSMatchmakingStack extends cdk.Stack {
  public readonly api: apigateway.RestApi;
  public readonly redisCluster: elasticache.CfnReplicationGroup;

  constructor(scope: Construct, id: string, props: FPSMatchmakingStackProps) {
    super(scope, id, props);

    // VPC for Redis
    const vpc = new ec2.Vpc(this, 'MatchmakingVPC', {
      maxAzs: 2,
      natGateways: 0, // Cost optimization
      subnetConfiguration: [
        {
          cidrMask: 24,
          name: 'Private',
          subnetType: ec2.SubnetType.PRIVATE_ISOLATED,
        },
      ],
    });

    // Security group for Redis
    const redisSecurityGroup = new ec2.SecurityGroup(this, 'RedisSecurityGroup', {
      vpc,
      description: 'Security group for Redis cluster',
      allowAllOutbound: false,
    });

    // Lambda security group
    const lambdaSecurityGroup = new ec2.SecurityGroup(this, 'LambdaSecurityGroup', {
      vpc,
      description: 'Security group for Lambda functions',
    });

    redisSecurityGroup.addIngressRule(
      lambdaSecurityGroup,
      ec2.Port.tcp(6379),
      'Allow Lambda to access Redis'
    );

    // Redis subnet group
    const subnetGroup = new elasticache.CfnSubnetGroup(this, 'RedisSubnetGroup', {
      description: 'Subnet group for Redis cluster',
      subnetIds: vpc.privateSubnets.map(subnet => subnet.subnetId),
    });

    // Redis cluster
    this.redisCluster = new elasticache.CfnReplicationGroup(this, 'RedisCluster', {
      replicationGroupDescription: 'Redis cluster for matchmaking',
      numCacheClusters: 1,
      engine: 'redis',
      cacheNodeType: 'cache.t3.micro',
      subnetGroupName: subnetGroup.ref,
      securityGroupIds: [redisSecurityGroup.securityGroupId],
      atRestEncryptionEnabled: true,
      transitEncryptionEnabled: false, // Simplified for cost
    });

    // Use provided IAM role or create default
    const lambdaRole = props.lambdaRole || new iam.Role(this, 'MatchmakingLambdaRole', {
      assumedBy: new iam.ServicePrincipal('lambda.amazonaws.com'),
      managedPolicies: [
        iam.ManagedPolicy.fromAwsManagedPolicyName('service-role/AWSLambdaVPCAccessExecutionRole'),
      ],
    });

    // Lambda functions
    const queueFunction = new lambda.Function(this, 'QueueFunction', {
      runtime: lambda.Runtime.PROVIDED_AL2,
      handler: 'bootstrap',
      code: lambda.Code.fromAsset('../FPS-Matchmaking/target/lambda/fps-matchmaking'),
      role: lambdaRole,
      timeout: cdk.Duration.seconds(30),
      memorySize: 512,
      vpc,
      securityGroups: [lambdaSecurityGroup],
      environment: {
        MM_REDIS_URL: `redis://${this.redisCluster.attrRedisEndpointAddress}:6379`,
        HANDLER_TYPE: 'queue',
      },
    });

    const statusFunction = new lambda.Function(this, 'StatusFunction', {
      runtime: lambda.Runtime.PROVIDED_AL2,
      handler: 'bootstrap',
      code: lambda.Code.fromAsset('../FPS-Matchmaking/target/lambda/fps-matchmaking'),
      role: lambdaRole,
      timeout: cdk.Duration.seconds(30),
      memorySize: 512,
      vpc,
      securityGroups: [lambdaSecurityGroup],
      environment: {
        MM_REDIS_URL: `redis://${this.redisCluster.attrRedisEndpointAddress}:6379`,
        HANDLER_TYPE: 'status',
      },
    });

    const regionsFunction = new lambda.Function(this, 'RegionsFunction', {
      runtime: lambda.Runtime.PROVIDED_AL2,
      handler: 'bootstrap',
      code: lambda.Code.fromAsset('../FPS-Matchmaking/target/lambda/fps-matchmaking'),
      role: lambdaRole,
      timeout: cdk.Duration.seconds(30),
      memorySize: 512,
      environment: {
        HANDLER_TYPE: 'regions',
      },
    });

    // API Gateway
    this.api = new apigateway.RestApi(this, 'MatchmakingApi', {
      restApiName: 'FPS Matchmaking API',
      description: 'Latency-based matchmaking service',
      defaultCorsPreflightOptions: {
        allowOrigins: apigateway.Cors.ALL_ORIGINS,
        allowMethods: apigateway.Cors.ALL_METHODS,
        allowHeaders: ['Content-Type', 'X-Amz-Date', 'Authorization', 'X-Api-Key'],
      },
    });

    // API Routes
    this.api.root.addResource('queue').addMethod('POST', new apigateway.LambdaIntegration(queueFunction));
    
    const status = this.api.root.addResource('status');
    status.addResource('{player_id}').addMethod('GET', new apigateway.LambdaIntegration(statusFunction));
    
    this.api.root.addResource('regions').addMethod('GET', new apigateway.LambdaIntegration(regionsFunction));

    // Outputs
    new cdk.CfnOutput(this, 'MatchmakingApiEndpoint', {
      value: this.api.url,
      description: 'Matchmaking API Gateway endpoint',
    });

    new cdk.CfnOutput(this, 'RedisEndpoint', {
      value: this.redisCluster.attrRedisEndpointAddress,
      description: 'Redis cluster endpoint',
    });
  }
}