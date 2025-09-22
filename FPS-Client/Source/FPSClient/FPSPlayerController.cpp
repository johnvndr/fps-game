#include "FPSPlayerController.h"
#include "GameFramework/Character.h"
#include "GameFramework/CharacterMovementComponent.h"
#include "Engine/Engine.h"
#include "Engine/World.h"

AFPSPlayerController::AFPSPlayerController()
{
    PrimaryActorTick.bCanEverTick = true;
    PrimaryActorTick.TickInterval = 0.0f; // Tick every frame for maximum responsiveness
    
    // Create network client
    NetworkClient = CreateDefaultSubobject<UFPSNetworkClient>(TEXT("NetworkClient"));
}

void AFPSPlayerController::BeginPlay()
{
    Super::BeginPlay();
    
    // Optimize performance
    if (bEnablePerformanceMode)
    {
        OptimizePerformance();
    }
    
    // Initialize network client
    if (NetworkClient)
    {
        NetworkClient->Initialize();
    }
}

void AFPSPlayerController::Tick(float DeltaTime)
{
    Super::Tick(DeltaTime);
    
    // Send network updates at specified rate
    float CurrentTime = GetWorld()->GetTimeSeconds();
    if (CurrentTime - LastNetworkUpdate >= (1.0f / NetworkUpdateRate))
    {
        SendMovementUpdate();
        LastNetworkUpdate = CurrentTime;
    }
}

void AFPSPlayerController::SetupInputComponent()
{
    Super::SetupInputComponent();
    
    // Movement
    InputComponent->BindAxis("MoveForward", this, &AFPSPlayerController::MoveForward);
    InputComponent->BindAxis("MoveRight", this, &AFPSPlayerController::MoveRight);
    InputComponent->BindAxis("Turn", this, &AFPSPlayerController::Turn);
    InputComponent->BindAxis("LookUp", this, &AFPSPlayerController::LookUp);
    
    // Actions
    InputComponent->BindAction("Jump", IE_Pressed, this, &AFPSPlayerController::StartJump);
    InputComponent->BindAction("Jump", IE_Released, this, &AFPSPlayerController::StopJump);
    InputComponent->BindAction("Sprint", IE_Pressed, this, &AFPSPlayerController::StartSprint);
    InputComponent->BindAction("Sprint", IE_Released, this, &AFPSPlayerController::StopSprint);
    InputComponent->BindAction("Crouch", IE_Pressed, this, &AFPSPlayerController::StartCrouch);
    InputComponent->BindAction("Crouch", IE_Released, this, &AFPSPlayerController::StopCrouch);
    InputComponent->BindAction("Prone", IE_Pressed, this, &AFPSPlayerController::StartProne);
    InputComponent->BindAction("Prone", IE_Released, this, &AFPSPlayerController::StopProne);
}

void AFPSPlayerController::MoveForward(float Value)
{
    CurrentInput.MoveZ = Value;
    
    if (APawn* ControlledPawn = GetPawn())
    {
        // Apply movement with speed based on current state
        float CurrentSpeed = WalkSpeed;
        if (bIsSprinting) CurrentSpeed = SprintSpeed;
        else if (bIsCrouching) CurrentSpeed = CrouchSpeed;
        else if (bIsProne) CurrentSpeed = ProneSpeed;
        
        FVector ForwardVector = ControlledPawn->GetActorForwardVector();
        ControlledPawn->AddMovementInput(ForwardVector, Value * (CurrentSpeed / WalkSpeed));
    }
}

void AFPSPlayerController::MoveRight(float Value)
{
    CurrentInput.MoveX = Value;
    
    if (APawn* ControlledPawn = GetPawn())
    {
        float CurrentSpeed = WalkSpeed;
        if (bIsSprinting) CurrentSpeed = SprintSpeed;
        else if (bIsCrouching) CurrentSpeed = CrouchSpeed;
        else if (bIsProne) CurrentSpeed = ProneSpeed;
        
        FVector RightVector = ControlledPawn->GetActorRightVector();
        ControlledPawn->AddMovementInput(RightVector, Value * (CurrentSpeed / WalkSpeed));
    }
}

void AFPSPlayerController::Turn(float Value)
{
    CurrentInput.Yaw = Value;
    AddYawInput(Value);
}

void AFPSPlayerController::LookUp(float Value)
{
    CurrentInput.Pitch = Value;
    AddPitchInput(Value);
}

void AFPSPlayerController::StartJump()
{
    bIsJumping = true;
    CurrentInput.bJump = true;
    
    if (ACharacter* Character = Cast<ACharacter>(GetPawn()))
    {
        Character->Jump();
    }
}

void AFPSPlayerController::StopJump()
{
    bIsJumping = false;
    CurrentInput.bJump = false;
    
    if (ACharacter* Character = Cast<ACharacter>(GetPawn()))
    {
        Character->StopJumping();
    }
}

void AFPSPlayerController::StartSprint()
{
    bIsSprinting = true;
    CurrentInput.bSprint = true;
    
    if (ACharacter* Character = Cast<ACharacter>(GetPawn()))
    {
        if (UCharacterMovementComponent* MovementComp = Character->GetCharacterMovement())
        {
            MovementComp->MaxWalkSpeed = SprintSpeed * 100.0f; // Convert to UE units
        }
    }
}

void AFPSPlayerController::StopSprint()
{
    bIsSprinting = false;
    CurrentInput.bSprint = false;
    
    if (ACharacter* Character = Cast<ACharacter>(GetPawn()))
    {
        if (UCharacterMovementComponent* MovementComp = Character->GetCharacterMovement())
        {
            MovementComp->MaxWalkSpeed = WalkSpeed * 100.0f;
        }
    }
}

void AFPSPlayerController::StartCrouch()
{
    bIsCrouching = true;
    CurrentInput.bCrouch = true;
    
    if (ACharacter* Character = Cast<ACharacter>(GetPawn()))
    {
        Character->Crouch();
        if (UCharacterMovementComponent* MovementComp = Character->GetCharacterMovement())
        {
            MovementComp->MaxWalkSpeedCrouched = CrouchSpeed * 100.0f;
        }
    }
}

void AFPSPlayerController::StopCrouch()
{
    bIsCrouching = false;
    CurrentInput.bCrouch = false;
    
    if (ACharacter* Character = Cast<ACharacter>(GetPawn()))
    {
        Character->UnCrouch();
    }
}

void AFPSPlayerController::StartProne()
{
    bIsProne = true;
    CurrentInput.bProne = true;
    // Prone implementation would go here
}

void AFPSPlayerController::StopProne()
{
    bIsProne = false;
    CurrentInput.bProne = false;
    // Prone implementation would go here
}

void AFPSPlayerController::SendMovementUpdate()
{
    if (NetworkClient && NetworkClient->IsConnected())
    {
        NetworkClient->SendMovementInput(CurrentInput);
    }
}

void AFPSPlayerController::OptimizePerformance()
{
    // Set target FPS
    if (GEngine)
    {
        GEngine->SetMaxFPS(TargetFPS);
    }
    
    // Optimize tick settings
    SetActorTickEnabled(true);
    SetActorTickInterval(0.0f);
    
    // Platform-specific optimizations
#if PLATFORM_WINDOWS || PLATFORM_PS5 || PLATFORM_XBOX
    // High-end platform optimizations
    if (GEngine)
    {
        GEngine->Exec(GetWorld(), TEXT("r.VSync 0"));
        GEngine->Exec(GetWorld(), TEXT("r.ScreenPercentage 100"));
    }
#elif PLATFORM_MOBILE
    // Mobile optimizations
    if (GEngine)
    {
        GEngine->Exec(GetWorld(), TEXT("r.MobileContentScaleFactor 1.0"));
        GEngine->Exec(GetWorld(), TEXT("r.Mobile.DisableVertexFog 1"));
    }
#endif
}