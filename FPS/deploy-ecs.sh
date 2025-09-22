#!/bin/bash

# ECS Deployment Script for FPS Game Server

REGION="us-east-1"
ACCOUNT_ID=$(aws sts get-caller-identity --query Account --output text)
REPO_NAME="fps-netcode"
IMAGE_TAG="latest"

echo "Building and deploying FPS Game Server to ECS..."

# Create ECR repository if it doesn't exist
aws ecr describe-repositories --repository-names $REPO_NAME --region $REGION 2>/dev/null || \
aws ecr create-repository --repository-name $REPO_NAME --region $REGION

# Get ECR login token
aws ecr get-login-password --region $REGION | docker login --username AWS --password-stdin $ACCOUNT_ID.dkr.ecr.$REGION.amazonaws.com

# Build and tag image
docker build -t $REPO_NAME:$IMAGE_TAG .
docker tag $REPO_NAME:$IMAGE_TAG $ACCOUNT_ID.dkr.ecr.$REGION.amazonaws.com/$REPO_NAME:$IMAGE_TAG

# Push to ECR
docker push $ACCOUNT_ID.dkr.ecr.$REGION.amazonaws.com/$REPO_NAME:$IMAGE_TAG

# Deploy CloudFormation stack
aws cloudformation deploy \
  --template-file aws-ecs-deploy.yml \
  --stack-name fps-ecs-stack \
  --parameter-overrides ImageURI=$ACCOUNT_ID.dkr.ecr.$REGION.amazonaws.com/$REPO_NAME:$IMAGE_TAG \
  --capabilities CAPABILITY_IAM \
  --region $REGION

echo "Deployment complete!"
echo "Load balancer DNS:"
aws cloudformation describe-stacks --stack-name fps-ecs-stack --query 'Stacks[0].Outputs[?OutputKey==`LoadBalancerDNS`].OutputValue' --output text --region $REGION