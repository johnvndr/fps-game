#!/usr/bin/env node
import 'source-map-support/register';
import * as cdk from 'aws-cdk-lib';
import { FPSNetcodeStack } from '../lib/fps-netcode-stack';
import { FPSMatchmakingStack } from '../lib/fps-matchmaking-stack';
import { FPSDatabaseStack } from '../lib/fps-database-stack';
import { FPSAuthStack } from '../lib/fps-auth-stack';
import { FPSPipelineStack } from '../lib/fps-pipeline-stack';
import { FPSIAMStack } from '../lib/fps-iam-stack';
import { FPSServiceDiscoveryStack } from '../lib/fps-service-discovery-stack';

const app = new cdk.App();

// Environment configuration
const env = {
  account: process.env.CDK_DEFAULT_ACCOUNT,
  region: process.env.CDK_DEFAULT_REGION || 'us-east-1',
};

// Shared database stack (deployed first)
const databaseStack = new FPSDatabaseStack(app, 'FPSDatabaseStack', {
  env,
  stackName: 'fps-database-stack',
});

// Authentication stack (depends on database)
const authStack = new FPSAuthStack(app, 'FPSAuthStack', {
  env,
  stackName: 'fps-auth-stack',
  databaseTable: databaseStack.gameDataTable,
});

// IAM stack (depends on database and auth)
const iamStack = new FPSIAMStack(app, 'FPSIAMStack', {
  env,
  stackName: 'fps-iam-stack',
  gameDataTable: databaseStack.gameDataTable,
  jwtSecret: authStack.jwtSecret,
});

// Matchmaking stack (depends on database and IAM)
const matchmakingStack = new FPSMatchmakingStack(app, 'FPSMatchmakingStack', {
  env,
  stackName: 'fps-matchmaking-stack',
  lambdaRole: iamStack.lambdaExecutionRole,
});

// Game server netcode stack (depends on IAM)
const netcodeStack = new FPSNetcodeStack(app, 'FPSNetcodeStack', {
  env,
  stackName: 'fps-netcode-stack',
  taskRole: iamStack.gameServerRole,
});

// Service discovery stack (depends on all API stacks)
const serviceDiscoveryStack = new FPSServiceDiscoveryStack(app, 'FPSServiceDiscoveryStack', {
  env,
  stackName: 'fps-service-discovery-stack',
  databaseApi: databaseStack.api,
  authApi: authStack.api,
  matchmakingApi: matchmakingStack.api,
  gameServerEndpoint: netcodeStack.loadBalancer.loadBalancerDnsName,
});

// CI/CD Pipeline stack
const pipelineStack = new FPSPipelineStack(app, 'FPSPipelineStack', {
  env,
  stackName: 'fps-pipeline-stack',
  netcodeStack,
  matchmakingStack,
  databaseStack,
  authStack,
});

// Add dependencies
authStack.addDependency(databaseStack);
iamStack.addDependency(databaseStack);
iamStack.addDependency(authStack);
matchmakingStack.addDependency(iamStack);
netcodeStack.addDependency(iamStack);
serviceDiscoveryStack.addDependency(databaseStack);
serviceDiscoveryStack.addDependency(authStack);
serviceDiscoveryStack.addDependency(matchmakingStack);
serviceDiscoveryStack.addDependency(netcodeStack);
pipelineStack.addDependency(serviceDiscoveryStack);

// Tags for all stacks
cdk.Tags.of(app).add('Project', 'FPS-Game');
cdk.Tags.of(app).add('Environment', process.env.ENVIRONMENT || 'dev');
cdk.Tags.of(app).add('Owner', 'GameDev-Team');