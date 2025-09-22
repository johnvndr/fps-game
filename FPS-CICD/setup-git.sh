#!/bin/bash

# FPS Game - Git Setup and Deployment Script

set -e

echo "🎮 FPS Game Infrastructure Setup"
echo "================================="

# Check prerequisites
command -v git >/dev/null 2>&1 || { echo "❌ Git is required but not installed. Aborting." >&2; exit 1; }
command -v aws >/dev/null 2>&1 || { echo "❌ AWS CLI is required but not installed. Aborting." >&2; exit 1; }
command -v node >/dev/null 2>&1 || { echo "❌ Node.js is required but not installed. Aborting." >&2; exit 1; }

# Configuration
read -p "Enter your GitHub username: " GITHUB_USERNAME
read -p "Enter your GitHub repository name (default: fps-game): " REPO_NAME
REPO_NAME=${REPO_NAME:-fps-game}

read -p "Enter your AWS region (default: us-east-1): " AWS_REGION
AWS_REGION=${AWS_REGION:-us-east-1}

echo ""
echo "📋 Configuration:"
echo "   GitHub: https://github.com/$GITHUB_USERNAME/$REPO_NAME"
echo "   AWS Region: $AWS_REGION"
echo ""

# Get AWS account ID
AWS_ACCOUNT_ID=$(aws sts get-caller-identity --query Account --output text)
echo "   AWS Account: $AWS_ACCOUNT_ID"

# Step 1: Initialize Git repository
echo "🔧 Step 1: Setting up Git repository..."

# Create project structure
mkdir -p fps-game-repo
cd fps-game-repo

# Copy all components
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

# OS
.DS_Store
Thumbs.db

# Unreal Engine
FPS-Client/Binaries/
FPS-Client/Intermediate/
FPS-Client/DerivedDataCache/
FPS-Client/Saved/

# Logs
*.log
logs/

# Environment
.env.local
.env.production
EOF

# Initialize git
git init
git add .
git commit -m "Initial commit: FPS game infrastructure"

echo "✅ Git repository initialized"

# Step 2: Setup AWS secrets
echo "🔐 Step 2: Setting up AWS secrets..."

read -s -p "Enter your GitHub Personal Access Token: " GITHUB_TOKEN
echo ""

# Create GitHub token secret
aws secretsmanager create-secret \
    --name "github-token" \
    --description "GitHub personal access token for CodePipeline" \
    --secret-string "$GITHUB_TOKEN" \
    --region $AWS_REGION || echo "Secret may already exist"

# Generate JWT secret
JWT_SECRET=$(openssl rand -base64 64 | tr -d '\n')
aws secretsmanager create-secret \
    --name "fps-auth-jwt-secret" \
    --description "JWT secret for FPS authentication" \
    --secret-string "{\"jwt_secret\":\"$JWT_SECRET\"}" \
    --region $AWS_REGION || echo "Secret may already exist"

echo "✅ AWS secrets configured"

# Step 3: Bootstrap CDK
echo "🚀 Step 3: Bootstrapping AWS CDK..."

export CDK_DEFAULT_ACCOUNT=$AWS_ACCOUNT_ID
export CDK_DEFAULT_REGION=$AWS_REGION

cd FPS-CICD
npm install
npx cdk bootstrap aws://$AWS_ACCOUNT_ID/$AWS_REGION

echo "✅ CDK bootstrapped"

# Step 4: Deploy infrastructure
echo "🏗️  Step 4: Deploying infrastructure..."

npm run build
npx cdk deploy --all --require-approval never

echo "✅ Infrastructure deployed"

# Step 5: Setup GitHub repository
echo "📡 Step 5: Setting up GitHub repository..."

cd ..
git remote add origin https://github.com/$GITHUB_USERNAME/$REPO_NAME.git
git branch -M main

echo ""
echo "⚠️  MANUAL STEP REQUIRED:"
echo "   1. Create repository at: https://github.com/$GITHUB_USERNAME/$REPO_NAME"
echo "   2. Then run: git push -u origin main"
echo ""

# Step 6: Configure GitHub secrets
echo "🔑 Step 6: GitHub Secrets Configuration"
echo ""
echo "Add these secrets to your GitHub repository:"
echo "   Go to: https://github.com/$GITHUB_USERNAME/$REPO_NAME/settings/secrets/actions"
echo ""
echo "   AWS_ACCESS_KEY_ID: [Your AWS Access Key]"
echo "   AWS_SECRET_ACCESS_KEY: [Your AWS Secret Key]"
echo "   AWS_ACCOUNT_ID: $AWS_ACCOUNT_ID"
echo ""

# Step 7: Get deployment endpoints
echo "📊 Step 7: Deployment Information"
echo ""

echo "API Endpoints:"
aws cloudformation describe-stacks --stack-name fps-database-stack --query 'Stacks[0].Outputs[?OutputKey==`DatabaseApiEndpoint`].OutputValue' --output text --region $AWS_REGION 2>/dev/null && echo " - Database API"
aws cloudformation describe-stacks --stack-name fps-auth-stack --query 'Stacks[0].Outputs[?OutputKey==`AuthApiEndpoint`].OutputValue' --output text --region $AWS_REGION 2>/dev/null && echo " - Auth API"
aws cloudformation describe-stacks --stack-name fps-matchmaking-stack --query 'Stacks[0].Outputs[?OutputKey==`MatchmakingApiEndpoint`].OutputValue' --output text --region $AWS_REGION 2>/dev/null && echo " - Matchmaking API"

echo ""
echo "Game Server:"
aws cloudformation describe-stacks --stack-name fps-netcode-stack --query 'Stacks[0].Outputs[?OutputKey==`LoadBalancerDNS`].OutputValue' --output text --region $AWS_REGION 2>/dev/null && echo " - Game Server Endpoint"

echo ""
echo "🎉 Setup Complete!"
echo ""
echo "Next steps:"
echo "1. Push code to GitHub: git push -u origin main"
echo "2. Configure GitHub secrets (see above)"
echo "3. Test the deployment pipeline"
echo "4. Monitor CloudWatch logs"
echo ""
echo "Pipeline will automatically deploy on every push to main branch!"