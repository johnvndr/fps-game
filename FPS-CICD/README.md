# FPS Game Infrastructure - AWS CDK

Complete AWS infrastructure deployment for FPS game using AWS CDK with CI/CD pipelines.

## Architecture Overview

### Components Deployed

1. **FPS Database Stack** - DynamoDB + Lambda API
2. **FPS Auth Stack** - JWT Authentication + WAF
3. **FPS Matchmaking Stack** - Redis + Lambda API
4. **FPS Netcode Stack** - ECS Fargate + Network Load Balancer
5. **FPS Pipeline Stack** - CI/CD with CodePipeline + CodeBuild

### Infrastructure Costs (Monthly Estimates)

| Component | Service | Cost |
|-----------|---------|------|
| Database | DynamoDB + Lambda | ~$50 |
| Auth | Lambda + Secrets Manager | ~$20 |
| Matchmaking | Redis + Lambda | ~$65 |
| Game Servers | ECS Fargate + NLB | ~$150 |
| CI/CD | CodePipeline + CodeBuild | ~$10 |
| **Total** | | **~$295/month** |

## Prerequisites

- AWS CLI configured
- Node.js 18+ installed
- Docker installed
- GitHub repository with source code
- GitHub personal access token

## Quick Start

### 1. Install Dependencies

```bash
cd FPS-CICD
npm install
npm install -g aws-cdk
```

### 2. Configure Environment

```bash
# Set your AWS account and region
export CDK_DEFAULT_ACCOUNT=123456789012
export CDK_DEFAULT_REGION=us-east-1
export ENVIRONMENT=dev
```

### 3. Bootstrap CDK

```bash
cdk bootstrap aws://$CDK_DEFAULT_ACCOUNT/$CDK_DEFAULT_REGION
```

### 4. Deploy Infrastructure

```bash
# Deploy all stacks
npm run deploy

# Or deploy individual stacks
cdk deploy FPSDatabaseStack
cdk deploy FPSAuthStack
cdk deploy FPSMatchmakingStack
cdk deploy FPSNetcodeStack
cdk deploy FPSPipelineStack
```

## Stack Dependencies

```
FPSDatabaseStack (base)
├── FPSAuthStack (depends on database)
├── FPSMatchmakingStack (depends on database)
└── FPSNetcodeStack (independent)
    └── FPSPipelineStack (depends on all)
```

## CI/CD Pipeline

### Pipeline Stages

1. **Source** - GitHub repository trigger
2. **Build** - Rust services compilation + Docker build
3. **Deploy** - CDK stack updates

### Build Process

- **Rust Services**: Compiled to Lambda-compatible binaries
- **Docker Images**: Built and pushed to ECR
- **Infrastructure**: Updated via CDK

### Triggered By

- Push to `main` branch
- Pull request merge
- Manual pipeline execution

## Configuration

### Environment Variables

```bash
# Database
DB_TABLE_NAME=fps-game-data
DB_LOG_LEVEL=info

# Authentication
AUTH_JWT_SECRET_ARN=arn:aws:secretsmanager:...
AUTH_LOG_LEVEL=info

# Matchmaking
MM_REDIS_URL=redis://cluster-endpoint:6379
MM_LOG_LEVEL=info

# Game Server
FPS_SERVER_HOST=0.0.0.0
FPS_SERVER_PORT=7777
FPS_TICK_RATE=60
```

### Scaling Configuration

- **ECS Service**: 2-10 tasks (auto-scaling on CPU)
- **Lambda**: Concurrent executions (auto-scaling)
- **DynamoDB**: Pay-per-request (auto-scaling)
- **Redis**: Single node (cost-optimized)

## Monitoring & Observability

### CloudWatch Dashboards

- **Game Server Metrics**: CPU, memory, network
- **Lambda Metrics**: Duration, errors, throttles
- **Database Metrics**: Read/write capacity, throttles
- **API Gateway**: Request count, latency, errors

### Alarms

- High error rates
- High latency
- Resource utilization
- Failed deployments

## Security Features

### Network Security

- **VPC**: Isolated network for Redis and ECS
- **Security Groups**: Restrictive ingress/egress rules
- **WAF**: Rate limiting and common attack protection

### Application Security

- **JWT**: Secure authentication tokens
- **Secrets Manager**: Encrypted secret storage
- **IAM**: Least privilege access policies

### Data Security

- **DynamoDB**: Encryption at rest
- **Redis**: Encryption at rest
- **S3**: Encrypted pipeline artifacts

## Disaster Recovery

### Backup Strategy

- **DynamoDB**: Point-in-time recovery enabled
- **ECR**: Image retention policy
- **S3**: Versioning enabled for artifacts

### Multi-Region Deployment

```bash
# Deploy to multiple regions
export CDK_DEFAULT_REGION=us-west-2
cdk deploy --all

export CDK_DEFAULT_REGION=eu-west-1
cdk deploy --all
```

## Troubleshooting

### Common Issues

1. **Lambda Cold Starts**: Provisioned concurrency for critical functions
2. **ECS Task Failures**: Check CloudWatch logs and task definition
3. **Redis Connection**: Verify security group and VPC configuration
4. **Pipeline Failures**: Check CodeBuild logs and IAM permissions

### Useful Commands

```bash
# View stack outputs
cdk list
aws cloudformation describe-stacks --stack-name FPSDatabaseStack

# Check service health
aws ecs describe-services --cluster fps-netcode-cluster --services fps-netcode-service

# View logs
aws logs tail /ecs/fps-netcode --follow
```

## Cost Optimization

### Recommendations

1. **Use Spot Instances**: For non-critical ECS tasks
2. **Reserved Capacity**: For predictable workloads
3. **Lifecycle Policies**: Automatic cleanup of old resources
4. **Right-sizing**: Monitor and adjust resource allocation

### Cost Monitoring

- **AWS Cost Explorer**: Track spending by service
- **Budgets**: Set alerts for cost thresholds
- **Resource Tags**: Track costs by component

The infrastructure is production-ready with enterprise-grade security, monitoring, and cost optimization features.