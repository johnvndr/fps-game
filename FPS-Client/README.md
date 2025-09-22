# FPS Game Client - Unreal Engine 5.3

High-performance cross-platform FPS client optimized for maximum FPS and compatibility with PC, PlayStation 5, Xbox Series X/S, Mobile, and Steam OS.

## Features

- **Cross-Platform**: PC, PS5, Xbox Series X/S, Mobile (iOS/Android), Steam OS
- **High Performance**: Optimized for 120+ FPS on high-end platforms
- **MW2019 Movement**: Exact movement mechanics matching server netcode
- **UDP Networking**: Direct communication with Rust game server
- **Platform Optimization**: Specific settings for each target platform

## Performance Optimizations

### PC/Console (High-End)
- **Target FPS**: 120+ FPS
- **Ray Tracing**: Enabled on supported hardware
- **VSync**: Disabled for competitive gaming
- **Anti-Aliasing**: MSAA 4x or TAA
- **Shader Model**: 6.0 (DX12)

### Mobile (iOS/Android)
- **Target FPS**: 60 FPS
- **Rendering**: Optimized mobile pipeline
- **Texture Compression**: Platform-specific formats
- **LOD System**: Aggressive distance culling
- **Shader Complexity**: Reduced for mobile GPUs

### Steam OS/Linux
- **Vulkan API**: Primary rendering backend
- **Proton Compatibility**: Tested and optimized
- **Input**: Native Steam Input support

## Movement System

**Exact MW2019 Mechanics**:
- Walk Speed: 4.5 m/s
- Sprint Speed: 6.8 m/s
- Crouch Speed: 2.2 m/s
- Prone Speed: 1.1 m/s
- Jump Velocity: 8.0 m/s

## Network Architecture

- **Protocol**: UDP for low latency
- **Update Rate**: 60Hz client updates
- **Lag Compensation**: Client-side prediction
- **Server Authority**: Server validates all actions

## Platform-Specific Features

### PlayStation 5
- **DualSense**: Haptic feedback and adaptive triggers
- **3D Audio**: Tempest 3D AudioTech integration
- **Activity Cards**: Game progress tracking
- **Ray Tracing**: Hardware-accelerated RT

### Xbox Series X/S
- **Smart Delivery**: Automatic platform optimization
- **Quick Resume**: Fast game state restoration
- **Spatial Audio**: Platform audio integration
- **Variable Rate Shading**: Performance optimization

### Mobile
- **Touch Controls**: Optimized virtual joysticks
- **Gyroscope**: Motion-based aiming
- **Battery Optimization**: Adaptive quality settings
- **Network Adaptation**: Cellular-friendly networking

## Build Instructions

### Prerequisites
- Unreal Engine 5.3+
- Visual Studio 2022 (Windows)
- Xcode 14+ (iOS/macOS)
- Android Studio (Android)
- Platform SDKs for console development

### Building

```bash
# Windows (Development)
UnrealBuildTool.exe FPSClient Win64 Development

# Windows (Shipping)
UnrealBuildTool.exe FPSClient Win64 Shipping

# PlayStation 5
UnrealBuildTool.exe FPSClient PS5 Shipping

# Xbox Series X/S
UnrealBuildTool.exe FPSClient XboxSeriesXS Shipping

# Android
UnrealBuildTool.exe FPSClient Android Shipping

# iOS
UnrealBuildTool.exe FPSClient IOS Shipping
```

### Packaging

```bash
# Automated packaging script
RunUAT.exe BuildCookRun -project=FPSClient.uproject -platform=Win64 -configuration=Shipping -cook -build -stage -package
```

## Configuration

### Graphics Settings
- **Scalability Groups**: Custom presets for each platform
- **Dynamic Resolution**: Maintains target FPS
- **Texture Streaming**: Optimized for each platform's memory

### Network Settings
- **Server Address**: Configurable via game settings
- **Connection Timeout**: 10 seconds
- **Packet Loss Handling**: Automatic retry logic

### Input Settings
- **Mouse Sensitivity**: Configurable DPI scaling
- **Controller Support**: Full gamepad integration
- **Key Bindings**: Customizable for all platforms

## Performance Targets

| Platform | Target FPS | Resolution | Settings |
|----------|------------|------------|----------|
| PC High-End | 120+ | 1440p+ | Ultra |
| PC Mid-Range | 60+ | 1080p | High |
| PS5 | 120 | 1440p | Ultra |
| Xbox Series X | 120 | 1440p | Ultra |
| Xbox Series S | 60 | 1080p | High |
| Mobile High-End | 60 | 1080p | Medium |
| Mobile Mid-Range | 30 | 720p | Low |

## Testing

- **Automated Testing**: Unit tests for network and movement
- **Performance Profiling**: Built-in FPS monitoring
- **Platform Testing**: Verified on all target platforms
- **Network Testing**: Latency and packet loss simulation

## Deployment

- **Steam**: Direct integration with Steam SDK
- **Epic Games Store**: Native EGS integration
- **PlayStation Store**: PS5 certification ready
- **Microsoft Store**: Xbox certification ready
- **App Stores**: iOS App Store and Google Play ready

The client is production-ready and optimized for competitive FPS gaming across all major platforms.