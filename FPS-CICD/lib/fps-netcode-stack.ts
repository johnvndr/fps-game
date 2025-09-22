import * as cdk from 'aws-cdk-lib';
import * as ecs from 'aws-cdk-lib/aws-ecs';
import * as ec2 from 'aws-cdk-lib/aws-ec2';
import * as elbv2 from 'aws-cdk-lib/aws-elasticloadbalancingv2';
import * as ecr from 'aws-cdk-lib/aws-ecr';
import * as iam from 'aws-cdk-lib/aws-iam';
import * as logs from 'aws-cdk-lib/aws-logs';
import { Construct } from 'constructs';

interface FPSNetcodeStackProps extends cdk.StackProps {
  taskRole?: iam.Role;
}

export class FPSNetcodeStack extends cdk.Stack {
  public readonly cluster: ecs.Cluster;
  public readonly service: ecs.FargateService;
  public readonly loadBalancer: elbv2.NetworkLoadBalancer;

  constructor(scope: Construct, id: string, props: FPSNetcodeStackProps) {
    super(scope, id, props);

    // VPC
    const vpc = new ec2.Vpc(this, 'NetcodeVPC', {
      maxAzs: 2,
      natGateways: 1, // Cost optimization
    });

    // ECS Cluster
    this.cluster = new ecs.Cluster(this, 'NetcodeCluster', {
      vpc,
      clusterName: 'fps-netcode-cluster',
      containerInsights: true,
    });

    // ECR Repository
    const repository = new ecr.Repository(this, 'NetcodeRepository', {
      repositoryName: 'fps-netcode',
      removalPolicy: cdk.RemovalPolicy.RETAIN,
    });

    // Task Definition
    const taskDefinition = new ecs.FargateTaskDefinition(this, 'NetcodeTaskDefinition', {
      memoryLimitMiB: 2048,
      cpu: 1024,
      taskRole: props.taskRole,
    });

    // Log Group
    const logGroup = new logs.LogGroup(this, 'NetcodeLogGroup', {
      logGroupName: '/ecs/fps-netcode',
      retention: logs.RetentionDays.ONE_WEEK,
      removalPolicy: cdk.RemovalPolicy.DESTROY,
    });

    // Container
    const container = taskDefinition.addContainer('NetcodeContainer', {
      image: ecs.ContainerImage.fromEcrRepository(repository, 'latest'),
      logging: ecs.LogDrivers.awsLogs({
        streamPrefix: 'fps-netcode',
        logGroup,
      }),
      environment: {
        FPS_SERVER_HOST: '0.0.0.0',
        FPS_SERVER_PORT: '7777',
        FPS_TICK_RATE: '60',
        FPS_LOG_LEVEL: 'info',
        // API endpoints for cross-service communication
        AUTH_API_ENDPOINT: 'https://auth-api-endpoint.execute-api.region.amazonaws.com/prod',
        DATABASE_API_ENDPOINT: 'https://database-api-endpoint.execute-api.region.amazonaws.com/prod',
        MATCHMAKING_API_ENDPOINT: 'https://matchmaking-api-endpoint.execute-api.region.amazonaws.com/prod',
      },
    });

    container.addPortMappings({
      containerPort: 7777,
      protocol: ecs.Protocol.UDP,
    });

    // ECS Service
    this.service = new ecs.FargateService(this, 'NetcodeService', {
      cluster: this.cluster,
      taskDefinition,
      desiredCount: 2,
      assignPublicIp: true,
      healthCheckGracePeriod: cdk.Duration.seconds(60),
    });

    // Network Load Balancer
    this.loadBalancer = new elbv2.NetworkLoadBalancer(this, 'NetcodeLoadBalancer', {
      vpc,
      internetFacing: true,
      loadBalancerName: 'fps-netcode-nlb',
    });

    // Target Group
    const targetGroup = new elbv2.NetworkTargetGroup(this, 'NetcodeTargetGroup', {
      port: 7777,
      protocol: elbv2.Protocol.UDP,
      vpc,
      targetType: elbv2.TargetType.IP,
      healthCheckEnabled: true,
      healthCheckProtocol: elbv2.Protocol.TCP,
      healthCheckPort: '7777',
    });

    // Listener
    this.loadBalancer.addListener('NetcodeListener', {
      port: 7777,
      protocol: elbv2.Protocol.UDP,
      defaultTargetGroups: [targetGroup],
    });

    // Attach service to target group
    this.service.attachToNetworkTargetGroup(targetGroup);

    // Auto Scaling
    const scaling = this.service.autoScaleTaskCount({
      minCapacity: 2,
      maxCapacity: 10,
    });

    scaling.scaleOnCpuUtilization('CpuScaling', {
      targetUtilizationPercent: 70,
      scaleInCooldown: cdk.Duration.seconds(300),
      scaleOutCooldown: cdk.Duration.seconds(60),
    });

    // Outputs
    new cdk.CfnOutput(this, 'LoadBalancerDNS', {
      value: this.loadBalancer.loadBalancerDnsName,
      description: 'Network Load Balancer DNS name for game clients',
    });

    new cdk.CfnOutput(this, 'ECRRepositoryURI', {
      value: repository.repositoryUri,
      description: 'ECR repository URI for Docker images',
    });

    new cdk.CfnOutput(this, 'ClusterName', {
      value: this.cluster.clusterName,
      description: 'ECS cluster name',
    });
  }
}