// Adapter Godot 4 .NET. STATUS: Written, belum dikompilasi/diuji di Godot (lihat documentation/SDK.md).
// Sertakan juga ../unity/HslSimulation.cs di proyek C#. GDScript murni butuh GDExtension (Not implemented).
using Godot;

public partial class HslNode : Node
{
    private Hsl.Simulation _sim;
    public override void _Ready() => _sim = new Hsl.Simulation(ProjectSettings.GlobalizePath("user://saves"));
    public string CallJson(string requestJson) => _sim.Call(requestJson);
    public override void _ExitTree() => _sim?.Dispose();
}

// Tambahkan sebagai node di scene lalu jalankan; hasil di panel Output.
public partial class HslSmokeNode : Node
{
    public override void _Ready()
    {
        var log = new System.Collections.Generic.List<string>();
        bool ok = Hsl.SmokeTest.Run(ProjectSettings.GlobalizePath("user://hsl-smoke"), log);
        foreach (var l in log) GD.Print("[HSL] " + l);
        GD.Print(ok ? "[HSL] SMOKE TEST: LOLOS" : "[HSL] SMOKE TEST: GAGAL");
    }
}
