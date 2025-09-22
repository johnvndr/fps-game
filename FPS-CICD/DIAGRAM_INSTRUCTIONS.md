# FPS Game Architecture Diagram - Draw.io Instructions

## How to Use the Diagram

### Option 1: Import into Draw.io (Recommended)

1. **Open Draw.io**
   - Go to https://app.diagrams.net/
   - Or use Draw.io desktop application

2. **Import the Diagram**
   - Click "Open Existing Diagram"
   - Select the file: `fps-architecture-diagram.drawio`
   - The complete architecture will load with all components

3. **Edit and Customize**
   - All elements are fully editable
   - Colors, text, and layout can be modified
   - Add your own components or annotations

### Option 2: Create New Diagram

If you prefer to create from scratch, use these components:

## Diagram Components

### Client Layer (Blue - #dae8fc)
- PC/Steam Client (Unreal 5) - 120+ FPS
- PlayStation 5 (Unreal 5) - 120 FPS  
- Xbox Series X/S (Unreal 5) - 60-120 FPS
- Mobile iOS/Android - 60 FPS
- Steam OS (Unreal 5) - 60+ FPS

### Edge Layer (Orange - #ffe6cc)
- CloudFront CDN
- WAF Protection
- Route53 DNS
- API Gateway Caching

### Application Layer (Green - #d5e8d4)

**Auth Service (Purple - #e1d5e7)**
- Lambda Functions: Register, Login, Validate, Refresh
- API Gateway + WAF

**Matchmaking Service (Purple - #e1d5e7)**
- Lambda Functions: Queue, Status, Regions
- Redis Cluster (Queue Management)

**Database Service (Purple - #e1d5e7)**
- Lambda Functions: CreatePlayer, SaveMatch, Leaderboard, GetStats
- API Gateway

**Game Server Layer (Purple - #e1d5e7)**
- Network Load Balancer (UDP 7777)
- ECS Fargate Cluster
- Game Server 1 & 2 (Rust, 60Hz Tick)
- ECR Repository

### Data Layer (Yellow - #fff2cc)
- DynamoDB (Single Table: Players/Matches/Stats)
- Secrets Manager (JWT Keys, API Keys)
- Parameter Store (Endpoints, Configuration)
- CloudWatch (Logs & Metrics, Monitoring)

### CI/CD Layer (Purple - #e1d5e7)
- GitHub Repository (Source Code)
- CodePipeline (Source→Build→Deploy)
- CodeBuild (Rust Build, Docker Build)
- S3 Bucket (Build Artifacts)

## Connection Types

### Data Flow Arrows
- **Thick Gray (3px)**: Client to Edge Layer
- **Medium Gray (2px)**: Between main layers
- **Thin Purple (1px)**: Service-to-service communication
- **Orange (2px)**: CI/CD deployment flow

### Service Communications
- Auth Service ↔ DynamoDB
- Matchmaking Service → Auth Service
- Game Server Layer → Auth Service
- Game Server Layer → Database Service

## Information Boxes

### Cost Information (Gray - #f0f0f0)
```
💰 MONTHLY COSTS
Database: $50
Auth: $20
Matchmaking: $65
Game Servers: $150
CI/CD: $10
TOTAL: $295/month
```

### Performance Information (Gray - #f0f0f0)
```
⚡ PERFORMANCE
Game Server: 60Hz Tick
API Latency: <100ms
Matchmaking: <5s
Auto-scaling: 2-10 tasks
Global CDN: <50ms
```

### Legend (Gray - #f0f0f0)
```
🔧 LEGEND
🔵 Client Platforms
🟡 AWS Services
🔴 Lambda Functions
🟢 Containers
🟣 Microservices
```

## Customization Tips

### Colors
- **Client Platforms**: Blue (#dae8fc)
- **AWS Infrastructure**: Yellow (#fff2cc)
- **Lambda Functions**: Red (#f8cecc)
- **Containers**: Green (#d5e8d4)
- **Microservices**: Purple (#e1d5e7)
- **Edge Services**: Orange (#ffe6cc)

### Layout
- **Horizontal Flow**: Client → Edge → Application → Data
- **Vertical Grouping**: Related services grouped together
- **Clear Separation**: Each layer clearly defined
- **Service Communication**: Arrows show data flow

### Text Formatting
- **Titles**: Bold, 16-18px
- **Service Names**: Bold, 12-14px
- **Details**: Regular, 10-12px
- **Costs/Performance**: Bold, 12px

## Export Options

From Draw.io, you can export as:
- **PNG**: High-resolution image
- **SVG**: Vector graphics (scalable)
- **PDF**: Document format
- **JPEG**: Standard image format

## Presentation Tips

1. **Start with Client Layer**: Show all supported platforms
2. **Explain Edge Layer**: Security and performance optimization
3. **Detail Application Layer**: Core game services
4. **Show Data Layer**: Storage and configuration
5. **Highlight CI/CD**: Automated deployment
6. **Emphasize Costs**: Monthly operational expenses
7. **Performance Metrics**: Real-time capabilities

The diagram is designed to be presentation-ready and can be used for:
- Architecture reviews
- Stakeholder presentations
- Technical documentation
- Cost analysis meetings
- Performance discussions