#pragma once

#include "CoreMinimal.h"
#include "GameFramework/PlayerController.h"
#include "Engine/Engine.h"
#include "FPSNetworkClient.h"
#include "FPSPlayerController.generated.h"

USTRUCT(BlueprintType)
struct FMovementInput
{
    GENERATED_BODY()

    UPROPERTY(BlueprintReadWrite)
    float MoveX = 0.0f;

    UPROPERTY(BlueprintReadWrite)
    float MoveZ = 0.0f;

    UPROPERTY(BlueprintReadWrite)
    float Pitch = 0.0f;

    UPROPERTY(BlueprintReadWrite)
    float Yaw = 0.0f;

    UPROPERTY(BlueprintReadWrite)
    bool bJump = false;

    UPROPERTY(BlueprintReadWrite)
    bool bSprint = false;

    UPROPERTY(BlueprintReadWrite)
    bool bCrouch = false;

    UPROPERTY(BlueprintReadWrite)
    bool bProne = false;
};

UCLASS()
class FPSCLIENT_API AFPSPlayerController : public APlayerController
{
    GENERATED_BODY()

public:
    AFPSPlayerController();

protected:
    virtual void BeginPlay() override;
    virtual void Tick(float DeltaTime) override;
    virtual void SetupInputComponent() override;

    // Network client
    UPROPERTY()
    class UFPSNetworkClient* NetworkClient;

    // Input handling
    UPROPERTY(BlueprintReadOnly, Category = "Input")
    FMovementInput CurrentInput;

    // Movement speeds (matching server config)
    UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "Movement")
    float WalkSpeed = 4.5f;

    UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "Movement")
    float SprintSpeed = 6.8f;

    UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "Movement")
    float CrouchSpeed = 2.2f;

    UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "Movement")
    float ProneSpeed = 1.1f;

    UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "Movement")
    float JumpVelocity = 8.0f;

    // Performance settings
    UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "Performance")
    int32 TargetFPS = 120;

    UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "Performance")
    bool bEnablePerformanceMode = true;

private:
    // Input functions
    void MoveForward(float Value);
    void MoveRight(float Value);
    void Turn(float Value);
    void LookUp(float Value);
    void StartJump();
    void StopJump();
    void StartSprint();
    void StopSprint();
    void StartCrouch();
    void StopCrouch();
    void StartProne();
    void StopProne();

    // Network update
    void SendMovementUpdate();
    
    // Performance optimization
    void OptimizePerformance();
    
    // Input state
    bool bIsJumping = false;
    bool bIsSprinting = false;
    bool bIsCrouching = false;
    bool bIsProne = false;

    // Network timing
    float NetworkUpdateRate = 60.0f; // 60Hz client updates
    float LastNetworkUpdate = 0.0f;
};