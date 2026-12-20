// Adapter Godot 4 (.NET). Diuji di CI (.github/workflows/godot.yml) — lihat documentation/GODOT.md untuk status dan batas.
// Berkas ini butuh HslSimulation.cs (adapters/unity/HslSimulation.cs) di proyek C# yang sama.
// Node ini bisa dipakai dari GDScript lewat hsl_client.gd (tanpa GDExtension).
using Godot;

public partial class HslNode : Node
{
    private Hsl.Simulation _sim;

    /// <summary>Folder simpanan; bawaan user://saves. Setel sebelum node masuk scene.</summary>
    [Export] public string SaveRoot { get; set; } = "user://saves";

    public override void _Ready() => _sim = new Hsl.Simulation(ProjectSettings.GlobalizePath(SaveRoot));

    /// <summary>Kirim permintaan JSON (documentation/API.md), terima respons JSON mentah.</summary>
    public string CallJson(string requestJson) => _sim.Call(requestJson);

    /// <summary>Versi kontrak C ABI pustaka yang termuat.</summary>
    public string AbiVersion() => Hsl.Simulation.AbiVersion();

    public override void _ExitTree() { _sim?.Dispose(); _sim = null; }
}
