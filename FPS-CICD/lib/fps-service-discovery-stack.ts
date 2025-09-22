import * as cdk from 'aws-cdk-lib';
import * as ssm from 'aws-cdk-lib/aws-ssm';
import * as apigateway from 'aws-cdk-lib/aws-apigateway';
import { Construct } from 'constructs';

interface FPSServiceDiscoveryStackProps extends cdk.StackProps {
  databaseApi: apigateway.RestApi;
  authApi: apigateway.RestApi;
  matchmakingApi: apigateway.RestApi;
  gameServerEndpoint: string;
}

export class FPSServiceDiscoveryStack extends cdk.Stack {
  constructor(scope: Construct, id: string, props: FPSServiceDiscoveryStackProps) {
    super(scope, id, props);

    // Store service endpoints in Systems Manager Parameter Store
    new ssm.StringParameter(this, 'DatabaseApiEndpoint', {
      parameterName: '/fps/services/database/endpoint',
      stringValue: props.databaseApi.url,
      description: 'Database API Gateway endpoint',
    });

    new ssm.StringParameter(this, 'AuthApiEndpoint', {
      parameterName: '/fps/services/auth/endpoint',
      stringValue: props.authApi.url,
      description: 'Authentication API Gateway endpoint',
    });

    new ssm.StringParameter(this, 'MatchmakingApiEndpoint', {
      parameterName: '/fps/services/matchmaking/endpoint',
      stringValue: props.matchmakingApi.url,
      description: 'Matchmaking API Gateway endpoint',
    });

    new ssm.StringParameter(this, 'GameServerEndpoint', {
      parameterName: '/fps/services/gameserver/endpoint',
      stringValue: props.gameServerEndpoint,
      description: 'Game server load balancer endpoint',
    });

    // Service configuration parameters
    new ssm.StringParameter(this, 'GameConfig', {
      parameterName: '/fps/config/game',
      stringValue: JSON.stringify({
        tickRate: 60,
        maxPlayers: 12,
        matchTimeout: 120,
        regions: ['us-east-1', 'us-west-2', 'eu-west-1'],
      }),
      description: 'Game configuration parameters',
    });

    // Cross-service communication configuration
    new ssm.StringParameter(this, 'ServiceMesh', {
      parameterName: '/fps/config/service-mesh',
      stringValue: JSON.stringify({
        retryAttempts: 3,
        timeoutMs: 5000,
        circuitBreakerThreshold: 5,
      }),
      description: 'Service mesh configuration',
    });

    // Outputs
    new cdk.CfnOutput(this, 'ServiceDiscoveryComplete', {
      value: 'All service endpoints registered in Parameter Store',
      description: 'Service discovery configuration status',
    });
  }
}