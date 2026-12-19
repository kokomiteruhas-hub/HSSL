// Adapter Unreal (GameInstanceSubsystem). STATUS: Written, belum dikompilasi/diuji di Unreal (lihat documentation/SDK.md).
// Build.cs: tambahkan adapters/generic ke PublicIncludePaths dan link hsl_api.dll.lib.
#pragma once
#include "CoreMinimal.h"
#include "Subsystems/GameInstanceSubsystem.h"
#include "hsl.h"
#include "HslSubsystem.generated.h"

UCLASS()
class UHslSubsystem : public UGameInstanceSubsystem
{
    GENERATED_BODY()
public:
    virtual void Initialize(FSubsystemCollectionBase &Collection) override
    {
        Super::Initialize(Collection);
        const FString Root = FPaths::ProjectSavedDir() / TEXT("Hsl");
        Handle = hsl_create(TCHAR_TO_UTF8(*Root));
    }
    virtual void Deinitialize() override
    {
        hsl_destroy(Handle);
        Handle = nullptr;
        Super::Deinitialize();
    }
    UFUNCTION(BlueprintCallable, Category = "HSL")
    FString Call(const FString &RequestJson)
    {
        char *Raw = hsl_call(Handle, TCHAR_TO_UTF8(*RequestJson));
        const FString Out = UTF8_TO_TCHAR(Raw);
        hsl_free_string(Raw);
        return Out;
    }
    /** Uji asap: panggil dari Blueprint/konsol; hasil berisi "LOLOS" atau "GAGAL". */
    UFUNCTION(BlueprintCallable, Category = "HSL")
    FString SelfTest()
    {
        const bool AbiOk = FCStringAnsi::Strcmp(hsl_abi_version(), "1.0") == 0;
        const bool Create = Call(TEXT("{\"op\":\"create\",\"seed\":7,\"config\":{\"population\":30}}")).Contains(TEXT("\"ok\":true"));
        const bool Step = Call(TEXT("{\"op\":\"step\",\"hours\":48}")).Contains(TEXT("\"ok\":true"));
        const bool Integrity = Call(TEXT("{\"op\":\"integrity\"}")).Contains(TEXT("\"ok\":true"));
        const bool BadRejected = !Call(TEXT("{\"op\":\"tidak_ada\"}")).Contains(TEXT("\"ok\":true"));
        return (AbiOk && Create && Step && Integrity && BadRejected) ? TEXT("HSL SELFTEST: LOLOS") : TEXT("HSL SELFTEST: GAGAL");
    }
private:
    HslHandle *Handle = nullptr;
};
