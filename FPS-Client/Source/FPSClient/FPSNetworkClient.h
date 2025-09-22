#pragma once

#include "CoreMinimal.h"
#include "UObject/NoExportTypes.h"
#include "Networking.h"
#include "Sockets.h"
#include "SocketSubsystem.h"
#include "Json.h"
#include "FPSPlayerController.h"
#include "FPSNetworkClient.generated.h"

USTRUCT(BlueprintType)
struct FNetworkPacket
{
    GENERATED_BODY()

    UPROPERTY(BlueprintReadWrite)
    FString PacketType;

    UPROPERTY(BlueprintReadWrite)
    FString PlayerId;

    UPROPERTY(BlueprintReadWrite)
    int32 Sequence = 0;

    UPROPERTY(BlueprintReadWrite)
    int64 Timestamp = 0;

    UPROPERTY(BlueprintReadWrite)
    FString Data;
};

USTRUCT(BlueprintType)
struct FServerInfo
{
    GENERATED_BODY()

    UPROPERTY(BlueprintReadWrite)
    FString ServerAddress = TEXT("127.0.0.1");

    UPROPERTY(BlueprintReadWrite)
    int32 ServerPort = 7777;

    UPROPERTY(BlueprintReadWrite)
    FString AuthToken;
};

UCLASS(BlueprintType)
class FPSCLIENT_API UFPSNetworkClient : public UObject
{
    GENERATED_BODY()

public:
    UFPSNetworkClient();

    // Network functions
    UFUNCTION(BlueprintCallable, Category = "Network")
    bool Initialize();

    UFUNCTION(BlueprintCallable, Category = "Network")
    bool ConnectToServer(const FServerInfo& ServerInfo);

    UFUNCTION(BlueprintCallable, Category = "Network")
    void Disconnect();

    UFUNCTION(BlueprintCallable, Category = "Network")
    bool IsConnected() const { return bIsConnected; }

    UFUNCTION(BlueprintCallable, Category = "Network")
    void SendMovementInput(const FMovementInput& Input);

    UFUNCTION(BlueprintCallable, Category = "Network")
    void SendPing();

    // Tick function for network updates
    void Tick(float DeltaTime);

protected:
    // Socket management
    FSocket* ClientSocket = nullptr;
    TSharedPtr<FInternetAddr> ServerAddress;
    
    // Connection state
    bool bIsConnected = false;
    FString PlayerId;
    int32 SequenceNumber = 0;
    
    // Network timing
    float LastPingTime = 0.0f;
    float PingInterval = 1.0f; // Send ping every second
    int64 LastPingTimestamp = 0;
    float CurrentPing = 0.0f;

    // Performance tracking
    int32 PacketsSent = 0;
    int32 PacketsReceived = 0;
    float NetworkUpdateRate = 60.0f; // 60Hz

private:
    // Packet handling
    bool SendPacket(const FNetworkPacket& Packet);
    void ReceivePackets();
    void ProcessPacket(const FNetworkPacket& Packet);
    
    // Serialization
    FString SerializePacket(const FNetworkPacket& Packet);
    bool DeserializePacket(const FString& Data, FNetworkPacket& OutPacket);
    
    // Utility
    int64 GetCurrentTimestamp();
    FString GeneratePlayerId();
    
    // Buffer for receiving data
    TArray<uint8> ReceiveBuffer;
    static const int32 MaxPacketSize = 1400;
};