// Adapter Unreal (GameInstanceSubsystem). BELUM DIKOMPILASI/DIUJI di Unreal.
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
private:
    HslHandle *Handle = nullptr;
};
