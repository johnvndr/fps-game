#include "FPSNetworkClient.h"
#include "Engine/Engine.h"
#include "Engine/World.h"
#include "Misc/Guid.h"
#include "Misc/DateTime.h"

UFPSNetworkClient::UFPSNetworkClient()
{
    ReceiveBuffer.SetNum(MaxPacketSize);
}

bool UFPSNetworkClient::Initialize()
{
    // Get socket subsystem
    ISocketSubsystem* SocketSubsystem = ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM);
    if (!SocketSubsystem)
    {
        UE_LOG(LogTemp, Error, TEXT("Failed to get socket subsystem"));
        return false;
    }

    // Create UDP socket
    ClientSocket = SocketSubsystem->CreateSocket(NAME_DGram, TEXT("FPS Client Socket"), false);
    if (!ClientSocket)
    {
        UE_LOG(LogTemp, Error, TEXT("Failed to create client socket"));
        return false;
    }

    // Set socket options for performance
    ClientSocket->SetNonBlocking(true);
    ClientSocket->SetReuseAddr(true);
    
    // Generate unique player ID
    PlayerId = GeneratePlayerId();
    
    UE_LOG(LogTemp, Log, TEXT("Network client initialized with Player ID: %s"), *PlayerId);
    return true;
}

bool UFPSNetworkClient::ConnectToServer(const FServerInfo& ServerInfo)
{
    if (!ClientSocket)
    {
        UE_LOG(LogTemp, Error, TEXT("Socket not initialized"));
        return false;
    }

    // Create server address
    ISocketSubsystem* SocketSubsystem = ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM);
    ServerAddress = SocketSubsystem->CreateInternetAddr();
    
    bool bIsValid = false;
    ServerAddress->SetIp(*ServerInfo.ServerAddress, bIsValid);
    ServerAddress->SetPort(ServerInfo.ServerPort);
    
    if (!bIsValid)
    {
        UE_LOG(LogTemp, Error, TEXT("Invalid server address: %s"), *ServerInfo.ServerAddress);
        return false;
    }

    // Send connection packet
    FNetworkPacket ConnectPacket;
    ConnectPacket.PacketType = TEXT("PlayerJoin");
    ConnectPacket.PlayerId = PlayerId;
    ConnectPacket.Sequence = ++SequenceNumber;
    ConnectPacket.Timestamp = GetCurrentTimestamp();
    
    if (SendPacket(ConnectPacket))
    {
        bIsConnected = true;
        UE_LOG(LogTemp, Log, TEXT("Connected to server: %s:%d"), *ServerInfo.ServerAddress, ServerInfo.ServerPort);
        return true;
    }

    return false;
}

void UFPSNetworkClient::Disconnect()
{
    if (bIsConnected && ClientSocket)
    {
        // Send disconnect packet
        FNetworkPacket DisconnectPacket;
        DisconnectPacket.PacketType = TEXT("PlayerLeave");
        DisconnectPacket.PlayerId = PlayerId;
        DisconnectPacket.Sequence = ++SequenceNumber;
        DisconnectPacket.Timestamp = GetCurrentTimestamp();
        
        SendPacket(DisconnectPacket);
    }

    bIsConnected = false;
    
    if (ClientSocket)
    {
        ClientSocket->Close();
        ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM)->DestroySocket(ClientSocket);
        ClientSocket = nullptr;
    }
    
    UE_LOG(LogTemp, Log, TEXT("Disconnected from server"));
}

void UFPSNetworkClient::SendMovementInput(const FMovementInput& Input)
{
    if (!bIsConnected || !ClientSocket)
    {
        return;
    }

    // Create movement packet
    FNetworkPacket MovementPacket;
    MovementPacket.PacketType = TEXT("MovementUpdate");
    MovementPacket.PlayerId = PlayerId;
    MovementPacket.Sequence = ++SequenceNumber;
    MovementPacket.Timestamp = GetCurrentTimestamp();
    
    // Serialize movement input to JSON
    TSharedPtr<FJsonObject> InputJson = MakeShareable(new FJsonObject);
    InputJson->SetNumberField(TEXT("move_x"), Input.MoveX);
    InputJson->SetNumberField(TEXT("move_z"), Input.MoveZ);
    InputJson->SetNumberField(TEXT("pitch"), Input.Pitch);
    InputJson->SetNumberField(TEXT("yaw"), Input.Yaw);
    InputJson->SetBoolField(TEXT("jump"), Input.bJump);
    InputJson->SetBoolField(TEXT("sprint"), Input.bSprint);
    InputJson->SetBoolField(TEXT("crouch"), Input.bCrouch);
    InputJson->SetBoolField(TEXT("prone"), Input.bProne);
    
    FString InputString;
    TSharedRef<TJsonWriter<>> Writer = TJsonWriterFactory<>::Create(&InputString);
    FJsonSerializer::Serialize(InputJson.ToSharedRef(), Writer);
    
    MovementPacket.Data = InputString;
    
    SendPacket(MovementPacket);
}

void UFPSNetworkClient::SendPing()
{
    if (!bIsConnected || !ClientSocket)
    {
        return;
    }

    FNetworkPacket PingPacket;
    PingPacket.PacketType = TEXT("Ping");
    PingPacket.PlayerId = PlayerId;
    PingPacket.Sequence = ++SequenceNumber;
    PingPacket.Timestamp = GetCurrentTimestamp();
    
    LastPingTimestamp = PingPacket.Timestamp;
    SendPacket(PingPacket);
}

void UFPSNetworkClient::Tick(float DeltaTime)
{
    if (!bIsConnected || !ClientSocket)
    {
        return;
    }

    // Receive packets
    ReceivePackets();
    
    // Send periodic ping
    LastPingTime += DeltaTime;
    if (LastPingTime >= PingInterval)
    {
        SendPing();
        LastPingTime = 0.0f;
    }
}

bool UFPSNetworkClient::SendPacket(const FNetworkPacket& Packet)
{
    if (!ClientSocket || !ServerAddress.IsValid())
    {
        return false;
    }

    FString PacketData = SerializePacket(Packet);
    
    // Convert to bytes
    FTCHARToUTF8 UTF8String(*PacketData);
    TArray<uint8> SendData;
    SendData.Append((uint8*)UTF8String.Get(), UTF8String.Length());
    
    int32 BytesSent = 0;
    bool bSent = ClientSocket->SendTo(SendData.GetData(), SendData.Num(), BytesSent, *ServerAddress);
    
    if (bSent && BytesSent > 0)
    {
        PacketsSent++;
        return true;
    }
    
    return false;
}

void UFPSNetworkClient::ReceivePackets()
{
    if (!ClientSocket)
    {
        return;
    }

    uint32 PendingDataSize = 0;
    while (ClientSocket->HasPendingData(PendingDataSize) && PendingDataSize > 0)
    {
        TSharedRef<FInternetAddr> FromAddr = ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM)->CreateInternetAddr();
        int32 BytesRead = 0;
        
        if (ClientSocket->RecvFrom(ReceiveBuffer.GetData(), ReceiveBuffer.Num(), BytesRead, *FromAddr))
        {
            if (BytesRead > 0)
            {
                PacketsReceived++;
                
                // Convert bytes to string
                FString ReceivedData = FString(UTF8_TO_TCHAR(reinterpret_cast<const ANSICHAR*>(ReceiveBuffer.GetData())));
                ReceivedData = ReceivedData.Left(BytesRead);
                
                // Deserialize and process packet
                FNetworkPacket ReceivedPacket;
                if (DeserializePacket(ReceivedData, ReceivedPacket))
                {
                    ProcessPacket(ReceivedPacket);
                }
            }
        }
    }
}

void UFPSNetworkClient::ProcessPacket(const FNetworkPacket& Packet)
{
    if (Packet.PacketType == TEXT("Pong"))
    {
        // Calculate ping
        int64 CurrentTime = GetCurrentTimestamp();
        CurrentPing = (CurrentTime - LastPingTimestamp) / 1000.0f; // Convert to seconds
        
        UE_LOG(LogTemp, VeryVerbose, TEXT("Ping: %.2fms"), CurrentPing * 1000.0f);
    }
    else if (Packet.PacketType == TEXT("GameStateUpdate"))
    {
        // Process game state update
        // This would update other players' positions, etc.
        UE_LOG(LogTemp, VeryVerbose, TEXT("Received game state update"));
    }
}

FString UFPSNetworkClient::SerializePacket(const FNetworkPacket& Packet)
{
    TSharedPtr<FJsonObject> JsonObject = MakeShareable(new FJsonObject);
    JsonObject->SetStringField(TEXT("packet_type"), Packet.PacketType);
    JsonObject->SetStringField(TEXT("player_id"), Packet.PlayerId);
    JsonObject->SetNumberField(TEXT("sequence"), Packet.Sequence);
    JsonObject->SetNumberField(TEXT("timestamp"), Packet.Timestamp);
    
    if (!Packet.Data.IsEmpty())
    {
        JsonObject->SetStringField(TEXT("data"), Packet.Data);
    }
    
    FString OutputString;
    TSharedRef<TJsonWriter<>> Writer = TJsonWriterFactory<>::Create(&OutputString);
    FJsonSerializer::Serialize(JsonObject.ToSharedRef(), Writer);
    
    return OutputString;
}

bool UFPSNetworkClient::DeserializePacket(const FString& Data, FNetworkPacket& OutPacket)
{
    TSharedPtr<FJsonObject> JsonObject;
    TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(Data);
    
    if (FJsonSerializer::Deserialize(Reader, JsonObject) && JsonObject.IsValid())
    {
        OutPacket.PacketType = JsonObject->GetStringField(TEXT("packet_type"));
        OutPacket.PlayerId = JsonObject->GetStringField(TEXT("player_id"));
        OutPacket.Sequence = JsonObject->GetIntegerField(TEXT("sequence"));
        OutPacket.Timestamp = JsonObject->GetNumberField(TEXT("timestamp"));
        OutPacket.Data = JsonObject->GetStringField(TEXT("data"));
        
        return true;
    }
    
    return false;
}

int64 UFPSNetworkClient::GetCurrentTimestamp()
{
    return FDateTime::UtcNow().ToUnixTimestamp() * 1000; // Milliseconds
}

FString UFPSNetworkClient::GeneratePlayerId()
{
    return FGuid::NewGuid().ToString();
}