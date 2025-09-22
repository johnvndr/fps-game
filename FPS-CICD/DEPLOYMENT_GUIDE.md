# FPS Game - Git Setup & Automated AWS Deployment

## Prerequisites

- AWS CLI configured with admin permissions
- Node.js 18+ installed
- Git installed
- GitHub account
- Docker installed

## Step 1: Create GitHub Repository

```bash
# Create new repository on GitHub (via web interface)
# Repository name: fps-game
# Make it private for game development
```

## Step 2: Initialize Git Repository

```bash
# Navigate to your project root
cd c:\Users\ordan6k\Documents

# Initialize git repository
git init fps-game-repo
cd fps-game-repo

# Copy all project directories
cp -r ../FPS ./
cp -r ../FPS-Database ./
cp -r ../FPS-Auth ./
cp -r ../FPS-Matchmaking ./
cp -r ../FPS-Client ./
cp -r ../FPS-CICD ./

# Create .gitignore
cat > .gitignore << 'EOF'
# Rust
target/
Cargo.lock
*.pdb

# Node.js
node_modules/
npm-debug.log*
yarn-debug.log*
yarn-error.log*
.npm
.yarn-integrity

# CDK
cdk.out/
*.js
*.d.ts

# AWS
.aws/
*.pem

# IDE
.vscode/
.idea/
*.swp
*.swo

# OS
.DS_Store
Thumbs.db

# Unreal Engine
FPS-Client/Binaries/
FPS-Client/Intermediate/
FPS-Client/DerivedDataCache/
FPS-Client/Saved/
FPS-Client/.vs/

# Logs
*.log
logs/

# Environment
.env.local
.env.production
EOF

# Add all files
git add .
git commit -m "Initial commit: FPS game infrastructure"

# Add remote origin (replace with your GitHub repo URL)
git remote add origin https://github.com/YOUR_USERNAME/fps-game.git
git branch -M main
git push -u origin main
```

## Step 3: Setup AWS Secrets

```bash
# Create GitHub Personal Access Token
# Go to GitHub Settings > Developer settings > Personal access tokens
# Generate token with repo permissions

# Store GitHub token in AWS Secrets Manager
aws secretsmanager create-secret \
    --name "github-token" \
    --description "GitHub personal access token for CodePipeline" \
    --secret-string "your-github-token-here"

# Create JWT secret for authentication
aws secretsmanager create-secret \
    --name "fps-auth-jwt-secret" \
    --description "JWT secret for FPS authentication" \
    --secret-string '{"jwt_secret":"your-256-bit-secret-key-here"}'
```

## Step 4: Bootstrap AWS CDK

```bash
# Set environment variables
export CDK_DEFAULT_ACCOUNT=$(aws sts get-caller-identity --query Account --output text)
export CDK_DEFAULT_REGION=us-east-1

# Bootstrap CDK in your account
cd FPS-CICD
npm install
npx cdk bootstrap aws://$CDK_DEFAULT_ACCOUNT/$CDK_DEFAULT_REGION
```

## Step 5: Deploy Infrastructure

```bash
# Deploy all stacks
npm run build
npx cdk deploy --all --require-approval never

# Or deploy step by step
npx cdk deploy FPSDatabaseStack
npx cdk deploy FPSAuthStack
npx cdk deploy FPSIAMStack
npx cdk deploy FPSMatchmakingStack
npx cdk deploy FPSNetcodeStack
npx cdk deploy FPSServiceDiscoveryStack
npx cdk deploy FPSPipelineStack
```

## Step 6: Setup Automated Deployments

The pipeline will automatically trigger on:
- Push to `main` branch
- Pull request merge
- Manual execution

### Pipeline Configuration

The CodePipeline includes:
1. **Source Stage**: GitHub webhook trigger
2. **Build Stage**: Rust compilation + Docker build
3. **Deploy Stage**: CDK stack updates

### Build Process

```yaml
# Automatic build steps:
1. Install Rust toolchain
2. Compile all Rust services to Lambda
3. Build Docker images for game servers
4. Push images to ECR
5. Update ECS services
6. Deploy Lambda functions
7. Update API Gateway endpoints
```

## Step 7: Environment Configuration

Create environment-specific configurations:

```bash
# Development environment
export ENVIRONMENT=dev
npx cdk deploy --all --context environment=dev

# Production environment
export ENVIRONMENT=prod
npx cdk deploy --all --context environment=prod
```

## Step 8: Verify Deployment

```bash
# Check stack status
aws cloudformation list-stacks --stack-status-filter CREATE_COMPLETE UPDATE_COMPLETE

# Get API endpoints
aws cloudformation describe-stacks --stack-name fps-database-stack --query 'Stacks[0].Outputs'
aws cloudformation describe-stacks --stack-name fps-auth-stack --query 'Stacks[0].Outputs'
aws cloudformation describe-stacks --stack-name fps-matchmaking-stack --query 'Stacks[0].Outputs'

# Check ECS service
aws ecs describe-services --cluster fps-netcode-cluster --services fps-netcode-service

# Check pipeline status
aws codepipeline get-pipeline-state --name fps-game-pipeline
```

## Step 9: Test the System

```bash
# Test authentication API
curl -X POST https://your-auth-api.execute-api.us-east-1.amazonaws.com/prod/auth/register \
  -H "Content-Type: application/json" \
  -d '{"username":"testuser","email":"test@example.com","password":"TestPass123!"}'

# Test database API
curl -X GET https://your-database-api.execute-api.us-east-1.amazonaws.com/prod/leaderboard

# Test matchmaking API
curl -X GET https://your-matchmaking-api.execute-api.us-east-1.amazonaws.com/prod/regions

# Test game server (UDP)
# Use the Rust test client from FPS directory
cd ../FPS
cargo run --example test_local
```

## Step 10: Monitoring & Maintenance

```bash
# View logs
aws logs tail /aws/lambda/fps-auth-register --follow
aws logs tail /ecs/fps-netcode --follow

# Monitor costs
aws ce get-cost-and-usage --time-period Start=2024-01-01,End=2024-01-31 --granularity MONTHLY --metrics BlendedCost

# Update services
git add .
git commit -m "Update game logic"
git push origin main
# Pipeline automatically triggers deployment
```

## Troubleshooting

### Common Issues

1. **CDK Bootstrap Failed**
```bash
# Delete and recreate bootstrap stack
aws cloudformation delete-stack --stack-name CDKToolkit
npx cdk bootstrap --force
```

2. **Pipeline Build Failed**
```bash
# Check CodeBuild logs
aws logs describe-log-groups --log-group-name-prefix /aws/codebuild/fps
aws logs tail /aws/codebuild/fps-rust-build --follow
```

3. **ECS Service Not Starting**
```bash
# Check ECS task logs
aws ecs describe-tasks --cluster fps-netcode-cluster --tasks $(aws ecs list-tasks --cluster fps-netcode-cluster --query 'taskArns[0]' --output text)
```

4. **Lambda Function Errors**
```bash
# Check Lambda logs
aws logs tail /aws/lambda/fps-auth-login --follow
```

### Rollback Procedure

```bash
# Rollback to previous version
aws ecs update-service --cluster fps-netcode-cluster --service fps-netcode-service --task-definition fps-netcode:PREVIOUS_REVISION

# Rollback CDK stacks
npx cdk deploy --rollback
```

## Security Checklist

- [ ] GitHub token stored in Secrets Manager
- [ ] JWT secrets properly configured
- [ ] IAM roles follow least privilege
- [ ] WAF rules configured for APIs
- [ ] VPC security groups properly configured
- [ ] DynamoDB encryption enabled
- [ ] CloudWatch logging enabled

## Cost Optimization

```bash
# Monitor costs daily
aws ce get-cost-and-usage --time-period Start=$(date -d '7 days ago' +%Y-%m-%d),End=$(date +%Y-%m-%d) --granularity DAILY --metrics BlendedCost

# Set up billing alerts
aws budgets create-budget --account-id $CDK_DEFAULT_ACCOUNT --budget file://budget.json
```

## Next Steps

1. **Setup Monitoring Dashboards**
2. **Configure Auto-scaling Policies**
3. **Setup Multi-region Deployment**
4. **Implement Blue/Green Deployments**
5. **Add Performance Testing**

Your FPS game infrastructure is now fully automated with Git-based deployments!