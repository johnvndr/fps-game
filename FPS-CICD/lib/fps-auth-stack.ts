import * as cdk from 'aws-cdk-lib';
import * as dynamodb from 'aws-cdk-lib/aws-dynamodb';
import * as lambda from 'aws-cdk-lib/aws-lambda';
import * as apigateway from 'aws-cdk-lib/aws-apigateway';
import * as iam from 'aws-cdk-lib/aws-iam';
import * as secretsmanager from 'aws-cdk-lib/aws-secretsmanager';
import * as wafv2 from 'aws-cdk-lib/aws-wafv2';
import { Construct } from 'constructs';

interface FPSAuthStackProps extends cdk.StackProps {
  databaseTable: dynamodb.Table;
}

export class FPSAuthStack extends cdk.Stack {
  public readonly api: apigateway.RestApi;
  public readonly jwtSecret: secretsmanager.Secret;

  constructor(scope: Construct, id: string, props: FPSAuthStackProps) {
    super(scope, id, props);

    // JWT Secret in Secrets Manager
    this.jwtSecret = new secretsmanager.Secret(this, 'JWTSecret', {
      secretName: 'fps-auth-jwt-secret',
      description: 'JWT secret for FPS authentication service',
      generateSecretString: {
        secretStringTemplate: JSON.stringify({ username: 'admin' }),
        generateStringKey: 'jwt_secret',
        excludeCharacters: '"@/\\',
        passwordLength: 64,
      },
    });

    // Lambda execution role
    const lambdaRole = new iam.Role(this, 'AuthLambdaRole', {
      assumedBy: new iam.ServicePrincipal('lambda.amazonaws.com'),
      managedPolicies: [
        iam.ManagedPolicy.fromAwsManagedPolicyName('service-role/AWSLambdaBasicExecutionRole'),
      ],
    });

    props.databaseTable.grantReadWriteData(lambdaRole);
    this.jwtSecret.grantRead(lambdaRole);

    // Lambda functions
    const registerFunction = new lambda.Function(this, 'RegisterFunction', {
      runtime: lambda.Runtime.PROVIDED_AL2,
      handler: 'bootstrap',
      code: lambda.Code.fromAsset('../FPS-Auth/target/lambda/fps-auth'),
      role: lambdaRole,
      timeout: cdk.Duration.seconds(30),
      memorySize: 512,
      environment: {
        AUTH_TABLE_NAME: props.databaseTable.tableName,
        AUTH_JWT_SECRET_ARN: this.jwtSecret.secretArn,
        HANDLER_TYPE: 'register',
      },
    });

    const loginFunction = new lambda.Function(this, 'LoginFunction', {
      runtime: lambda.Runtime.PROVIDED_AL2,
      handler: 'bootstrap',
      code: lambda.Code.fromAsset('../FPS-Auth/target/lambda/fps-auth'),
      role: lambdaRole,
      timeout: cdk.Duration.seconds(30),
      memorySize: 512,
      environment: {
        AUTH_TABLE_NAME: props.databaseTable.tableName,
        AUTH_JWT_SECRET_ARN: this.jwtSecret.secretArn,
        HANDLER_TYPE: 'login',
      },
    });

    const refreshFunction = new lambda.Function(this, 'RefreshFunction', {
      runtime: lambda.Runtime.PROVIDED_AL2,
      handler: 'bootstrap',
      code: lambda.Code.fromAsset('../FPS-Auth/target/lambda/fps-auth'),
      role: lambdaRole,
      timeout: cdk.Duration.seconds(30),
      memorySize: 512,
      environment: {
        AUTH_TABLE_NAME: props.databaseTable.tableName,
        AUTH_JWT_SECRET_ARN: this.jwtSecret.secretArn,
        HANDLER_TYPE: 'refresh',
      },
    });

    const validateFunction = new lambda.Function(this, 'ValidateFunction', {
      runtime: lambda.Runtime.PROVIDED_AL2,
      handler: 'bootstrap',
      code: lambda.Code.fromAsset('../FPS-Auth/target/lambda/fps-auth'),
      role: lambdaRole,
      timeout: cdk.Duration.seconds(30),
      memorySize: 512,
      environment: {
        AUTH_TABLE_NAME: props.databaseTable.tableName,
        AUTH_JWT_SECRET_ARN: this.jwtSecret.secretArn,
        HANDLER_TYPE: 'validate',
      },
    });

    // API Gateway
    this.api = new apigateway.RestApi(this, 'AuthApi', {
      restApiName: 'FPS Authentication API',
      description: 'JWT authentication service for FPS game',
      defaultCorsPreflightOptions: {
        allowOrigins: apigateway.Cors.ALL_ORIGINS,
        allowMethods: apigateway.Cors.ALL_METHODS,
        allowHeaders: ['Content-Type', 'X-Amz-Date', 'Authorization', 'X-Api-Key'],
      },
    });

    // API Routes
    const auth = this.api.root.addResource('auth');
    auth.addResource('register').addMethod('POST', new apigateway.LambdaIntegration(registerFunction));
    auth.addResource('login').addMethod('POST', new apigateway.LambdaIntegration(loginFunction));
    auth.addResource('refresh').addMethod('POST', new apigateway.LambdaIntegration(refreshFunction));
    auth.addResource('validate').addMethod('POST', new apigateway.LambdaIntegration(validateFunction));

    // WAF for API protection
    const webAcl = new wafv2.CfnWebACL(this, 'AuthWebACL', {
      scope: 'REGIONAL',
      defaultAction: { allow: {} },
      rules: [
        {
          name: 'RateLimitRule',
          priority: 1,
          statement: {
            rateBasedStatement: {
              limit: 1000,
              aggregateKeyType: 'IP',
            },
          },
          action: { block: {} },
          visibilityConfig: {
            sampledRequestsEnabled: true,
            cloudWatchMetricsEnabled: true,
            metricName: 'RateLimitRule',
          },
        },
        {
          name: 'AWSManagedRulesCommonRuleSet',
          priority: 2,
          overrideAction: { none: {} },
          statement: {
            managedRuleGroupStatement: {
              vendorName: 'AWS',
              name: 'AWSManagedRulesCommonRuleSet',
            },
          },
          visibilityConfig: {
            sampledRequestsEnabled: true,
            cloudWatchMetricsEnabled: true,
            metricName: 'CommonRuleSetMetric',
          },
        },
      ],
      visibilityConfig: {
        sampledRequestsEnabled: true,
        cloudWatchMetricsEnabled: true,
        metricName: 'AuthWebACL',
      },
    });

    // Associate WAF with API Gateway
    new wafv2.CfnWebACLAssociation(this, 'AuthWebACLAssociation', {
      resourceArn: `arn:aws:apigateway:${this.region}::/restapis/${this.api.restApiId}/stages/${this.api.deploymentStage.stageName}`,
      webAclArn: webAcl.attrArn,
    });

    // Outputs
    new cdk.CfnOutput(this, 'AuthApiEndpoint', {
      value: this.api.url,
      description: 'Authentication API Gateway endpoint',
    });

    new cdk.CfnOutput(this, 'JWTSecretArn', {
      value: this.jwtSecret.secretArn,
      description: 'JWT secret ARN in Secrets Manager',
    });
  }
}