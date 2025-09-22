import * as cdk from 'aws-cdk-lib';
import * as dynamodb from 'aws-cdk-lib/aws-dynamodb';
import * as lambda from 'aws-cdk-lib/aws-lambda';
import * as apigateway from 'aws-cdk-lib/aws-apigateway';
import * as iam from 'aws-cdk-lib/aws-iam';
import { Construct } from 'constructs';

export class FPSDatabaseStack extends cdk.Stack {
  public readonly gameDataTable: dynamodb.Table;
  public readonly api: apigateway.RestApi;

  constructor(scope: Construct, id: string, props?: cdk.StackProps) {
    super(scope, id, props);

    // DynamoDB Table (Single table design)
    this.gameDataTable = new dynamodb.Table(this, 'GameDataTable', {
      tableName: 'fps-game-data',
      partitionKey: { name: 'pk', type: dynamodb.AttributeType.STRING },
      sortKey: { name: 'sk', type: dynamodb.AttributeType.STRING },
      billingMode: dynamodb.BillingMode.PAY_PER_REQUEST,
      timeToLiveAttribute: 'ttl',
      pointInTimeRecovery: true,
      removalPolicy: cdk.RemovalPolicy.RETAIN,
    });

    // Global Secondary Index for queries
    this.gameDataTable.addGlobalSecondaryIndex({
      indexName: 'GSI1',
      partitionKey: { name: 'gsi1pk', type: dynamodb.AttributeType.STRING },
      sortKey: { name: 'gsi1sk', type: dynamodb.AttributeType.STRING },
    });

    // Lambda execution role
    const lambdaRole = new iam.Role(this, 'DatabaseLambdaRole', {
      assumedBy: new iam.ServicePrincipal('lambda.amazonaws.com'),
      managedPolicies: [
        iam.ManagedPolicy.fromAwsManagedPolicyName('service-role/AWSLambdaBasicExecutionRole'),
      ],
    });

    this.gameDataTable.grantReadWriteData(lambdaRole);

    // Lambda functions for database operations
    const createPlayerFunction = new lambda.Function(this, 'CreatePlayerFunction', {
      runtime: lambda.Runtime.PROVIDED_AL2,
      handler: 'bootstrap',
      code: lambda.Code.fromAsset('../FPS-Database/target/lambda/fps-database'),
      role: lambdaRole,
      timeout: cdk.Duration.seconds(30),
      memorySize: 512,
      environment: {
        DB_TABLE_NAME: this.gameDataTable.tableName,
        HANDLER_TYPE: 'create_player',
      },
    });

    const getPlayerFunction = new lambda.Function(this, 'GetPlayerFunction', {
      runtime: lambda.Runtime.PROVIDED_AL2,
      handler: 'bootstrap',
      code: lambda.Code.fromAsset('../FPS-Database/target/lambda/fps-database'),
      role: lambdaRole,
      timeout: cdk.Duration.seconds(30),
      memorySize: 512,
      environment: {
        DB_TABLE_NAME: this.gameDataTable.tableName,
        HANDLER_TYPE: 'get_player',
      },
    });

    const saveMatchFunction = new lambda.Function(this, 'SaveMatchFunction', {
      runtime: lambda.Runtime.PROVIDED_AL2,
      handler: 'bootstrap',
      code: lambda.Code.fromAsset('../FPS-Database/target/lambda/fps-database'),
      role: lambdaRole,
      timeout: cdk.Duration.seconds(30),
      memorySize: 512,
      environment: {
        DB_TABLE_NAME: this.gameDataTable.tableName,
        HANDLER_TYPE: 'save_match',
      },
    });

    const getLeaderboardFunction = new lambda.Function(this, 'GetLeaderboardFunction', {
      runtime: lambda.Runtime.PROVIDED_AL2,
      handler: 'bootstrap',
      code: lambda.Code.fromAsset('../FPS-Database/target/lambda/fps-database'),
      role: lambdaRole,
      timeout: cdk.Duration.seconds(30),
      memorySize: 512,
      environment: {
        DB_TABLE_NAME: this.gameDataTable.tableName,
        HANDLER_TYPE: 'get_leaderboard',
      },
    });

    // API Gateway
    this.api = new apigateway.RestApi(this, 'DatabaseApi', {
      restApiName: 'FPS Database API',
      description: 'API for FPS game database operations',
      defaultCorsPreflightOptions: {
        allowOrigins: apigateway.Cors.ALL_ORIGINS,
        allowMethods: apigateway.Cors.ALL_METHODS,
        allowHeaders: ['Content-Type', 'X-Amz-Date', 'Authorization', 'X-Api-Key'],
      },
    });

    // API Routes
    const players = this.api.root.addResource('players');
    players.addMethod('POST', new apigateway.LambdaIntegration(createPlayerFunction));
    
    const player = players.addResource('{player_id}');
    player.addMethod('GET', new apigateway.LambdaIntegration(getPlayerFunction));

    const matches = this.api.root.addResource('matches');
    matches.addMethod('POST', new apigateway.LambdaIntegration(saveMatchFunction));

    const leaderboard = this.api.root.addResource('leaderboard');
    leaderboard.addMethod('GET', new apigateway.LambdaIntegration(getLeaderboardFunction));

    // Outputs
    new cdk.CfnOutput(this, 'DatabaseApiEndpoint', {
      value: this.api.url,
      description: 'Database API Gateway endpoint',
    });

    new cdk.CfnOutput(this, 'GameDataTableName', {
      value: this.gameDataTable.tableName,
      description: 'DynamoDB table name',
    });
  }
}