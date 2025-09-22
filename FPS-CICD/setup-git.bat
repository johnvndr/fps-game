@echo off
setlocal enabledelayedexpansion

echo 🎮 FPS Game Infrastructure Setup
echo =================================
echo.

REM Check prerequisites
where git >nul 2>nul
if %errorlevel% neq 0 (
    echo ❌ Git is required but not installed. Please install Git first.
    pause
    exit /b 1
)

where aws >nul 2>nul
if %errorlevel% neq 0 (
    echo ❌ AWS CLI is required but not installed. Please install AWS CLI first.
    pause
    exit /b 1
)

where node >nul 2>nul
if %errorlevel% neq 0 (
    echo ❌ Node.js is required but not installed. Please install Node.js first.
    pause
    exit /b 1
)

REM Configuration
set /p GITHUB_USERNAME="Enter your GitHub username: "
set /p REPO_NAME="Enter your GitHub repository name (default: fps-game): "
if "%REPO_NAME%"=="" set REPO_NAME=fps-game

set /p AWS_REGION="Enter your AWS region (default: us-east-1): "
if "%AWS_REGION%"=="" set AWS_REGION=us-east-1

echo.
echo 📋 Configuration:
echo    GitHub: https://github.com/%GITHUB_USERNAME%/%REPO_NAME%
echo    AWS Region: %AWS_REGION%
echo.

REM Get AWS account ID
for /f "tokens=*" %%i in ('aws sts get-caller-identity --query Account --output text') do set AWS_ACCOUNT_ID=%%i
echo    AWS Account: %AWS_ACCOUNT_ID%
echo.

REM Step 1: Initialize Git repository
echo 🔧 Step 1: Setting up Git repository...

REM Create project structure
if not exist fps-game-repo mkdir fps-game-repo
cd fps-game-repo

REM Copy all components
xcopy ..\FPS .\FPS\ /E /I /Q
xcopy ..\FPS-Database .\FPS-Database\ /E /I /Q
xcopy ..\FPS-Auth .\FPS-Auth\ /E /I /Q
xcopy ..\FPS-Matchmaking .\FPS-Matchmaking\ /E /I /Q
xcopy ..\FPS-Client .\FPS-Client\ /E /I /Q
xcopy ..\FPS-CICD .\FPS-CICD\ /E /I /Q

REM Create .gitignore
(
echo # Rust
echo target/
echo Cargo.lock
echo *.pdb
echo.
echo # Node.js
echo node_modules/
echo npm-debug.log*
echo yarn-debug.log*
echo yarn-error.log*
echo .npm
echo.
echo # CDK
echo cdk.out/
echo *.js
echo *.d.ts
echo.
echo # AWS
echo .aws/
echo *.pem
echo.
echo # IDE
echo .vscode/
echo .idea/
echo *.swp
echo.
echo # OS
echo .DS_Store
echo Thumbs.db
echo.
echo # Unreal Engine
echo FPS-Client/Binaries/
echo FPS-Client/Intermediate/
echo FPS-Client/DerivedDataCache/
echo FPS-Client/Saved/
echo.
echo # Logs
echo *.log
echo logs/
echo.
echo # Environment
echo .env.local
echo .env.production
) > .gitignore

REM Initialize git
git init
git add .
git commit -m "Initial commit: FPS game infrastructure"

echo ✅ Git repository initialized

REM Step 2: Setup AWS secrets
echo 🔐 Step 2: Setting up AWS secrets...

set /p GITHUB_TOKEN="Enter your GitHub Personal Access Token: "

REM Create GitHub token secret
aws secretsmanager create-secret --name "github-token" --description "GitHub personal access token for CodePipeline" --secret-string "%GITHUB_TOKEN%" --region %AWS_REGION% 2>nul || echo Secret may already exist

REM Generate JWT secret (simplified for Windows)
set JWT_SECRET=your-super-secret-jwt-key-change-in-production-256-bits-long-key
aws secretsmanager create-secret --name "fps-auth-jwt-secret" --description "JWT secret for FPS authentication" --secret-string "{\"jwt_secret\":\"%JWT_SECRET%\"}" --region %AWS_REGION% 2>nul || echo Secret may already exist

echo ✅ AWS secrets configured

REM Step 3: Bootstrap CDK
echo 🚀 Step 3: Bootstrapping AWS CDK...

set CDK_DEFAULT_ACCOUNT=%AWS_ACCOUNT_ID%
set CDK_DEFAULT_REGION=%AWS_REGION%

cd FPS-CICD
call npm install
call npx cdk bootstrap aws://%AWS_ACCOUNT_ID%/%AWS_REGION%

echo ✅ CDK bootstrapped

REM Step 4: Deploy infrastructure
echo 🏗️  Step 4: Deploying infrastructure...

call npm run build
call npx cdk deploy --all --require-approval never

echo ✅ Infrastructure deployed

REM Step 5: Setup GitHub repository
echo 📡 Step 5: Setting up GitHub repository...

cd ..
git remote add origin https://github.com/%GITHUB_USERNAME%/%REPO_NAME%.git
git branch -M main

echo.
echo ⚠️  MANUAL STEP REQUIRED:
echo    1. Create repository at: https://github.com/%GITHUB_USERNAME%/%REPO_NAME%
echo    2. Then run: git push -u origin main
echo.

REM Step 6: Configure GitHub secrets
echo 🔑 Step 6: GitHub Secrets Configuration
echo.
echo Add these secrets to your GitHub repository:
echo    Go to: https://github.com/%GITHUB_USERNAME%/%REPO_NAME%/settings/secrets/actions
echo.
echo    AWS_ACCESS_KEY_ID: [Your AWS Access Key]
echo    AWS_SECRET_ACCESS_KEY: [Your AWS Secret Key]
echo    AWS_ACCOUNT_ID: %AWS_ACCOUNT_ID%
echo.

REM Step 7: Get deployment endpoints
echo 📊 Step 7: Deployment Information
echo.

echo API Endpoints:
aws cloudformation describe-stacks --stack-name fps-database-stack --query "Stacks[0].Outputs[?OutputKey=='DatabaseApiEndpoint'].OutputValue" --output text --region %AWS_REGION% 2>nul && echo  - Database API
aws cloudformation describe-stacks --stack-name fps-auth-stack --query "Stacks[0].Outputs[?OutputKey=='AuthApiEndpoint'].OutputValue" --output text --region %AWS_REGION% 2>nul && echo  - Auth API
aws cloudformation describe-stacks --stack-name fps-matchmaking-stack --query "Stacks[0].Outputs[?OutputKey=='MatchmakingApiEndpoint'].OutputValue" --output text --region %AWS_REGION% 2>nul && echo  - Matchmaking API

echo.
echo Game Server:
aws cloudformation describe-stacks --stack-name fps-netcode-stack --query "Stacks[0].Outputs[?OutputKey=='LoadBalancerDNS'].OutputValue" --output text --region %AWS_REGION% 2>nul && echo  - Game Server Endpoint

echo.
echo 🎉 Setup Complete!
echo.
echo Next steps:
echo 1. Push code to GitHub: git push -u origin main
echo 2. Configure GitHub secrets (see above)
echo 3. Test the deployment pipeline
echo 4. Monitor CloudWatch logs
echo.
echo Pipeline will automatically deploy on every push to main branch!
echo.
pause