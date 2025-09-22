using UnrealBuildTool;

public class FPSClient : ModuleRules
{
	public FPSClient(ReadOnlyTargetRules Target) : base(Target)
	{
		PCHUsage = PCHUsageMode.UseExplicitOrSharedPCHs;
		
		// Performance optimizations
		bUseUnity = true;
		MinFilesUsingPrecompiledHeaderOverride = 1;
		bFasterWithoutUnity = false;

		PublicDependencyModuleNames.AddRange(new string[] { 
			"Core", 
			"CoreUObject", 
			"Engine", 
			"InputCore",
			"EnhancedInput",
			"Networking",
			"Sockets",
			"Json",
			"JsonUtilities",
			"HTTP",
			"OnlineSubsystem",
			"OnlineSubsystemUtils"
		});

		PrivateDependencyModuleNames.AddRange(new string[] { 
			"Slate", 
			"SlateCore",
			"UMG",
			"RenderCore",
			"RHI"
		});

		// Platform-specific optimizations
		if (Target.Platform == UnrealTargetPlatform.Win64)
		{
			PublicDefinitions.Add("PLATFORM_WINDOWS=1");
		}
		else if (Target.Platform == UnrealTargetPlatform.PS5)
		{
			PublicDefinitions.Add("PLATFORM_PS5=1");
		}
		else if (Target.Platform == UnrealTargetPlatform.XboxSeriesXS)
		{
			PublicDefinitions.Add("PLATFORM_XBOX=1");
		}
		else if (Target.Platform == UnrealTargetPlatform.Android)
		{
			PublicDefinitions.Add("PLATFORM_MOBILE=1");
		}

		// Performance defines
		PublicDefinitions.AddRange(new string[] {
			"WITH_PERFORMANCE_TRACKING=1",
			"ENABLE_NETWORK_OPTIMIZATION=1"
		});
	}
}