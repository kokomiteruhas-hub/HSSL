// Adapter Godot 4 .NET. BELUM DIKOMPILASI/DIUJI. Sertakan juga ../unity/HslSimulation.cs di proyek C#.
// Untuk GDScript murni diperlukan GDExtension di atas ../generic/hsl.hpp (belum dibuat).
using Godot;

public partial class HslNode : Node
{
    private Hsl.Simulation _sim;
    public override void _Ready() => _sim = new Hsl.Simulation(ProjectSettings.GlobalizePath("user://saves"));
    public string Call_(string requestJson) => _sim.Call(requestJson);
    public override void _ExitTree() => _sim?.Dispose();
}
