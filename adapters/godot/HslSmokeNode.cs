// Tambahkan sebagai node di scene lalu jalankan; hasil di panel Output dan properti Passed.
using Godot;

public partial class HslSmokeNode : Node
{
    public bool Passed { get; private set; }
    public string Report { get; private set; } = "";

    public override void _Ready()
    {
        var log = new System.Collections.Generic.List<string>();
        Passed = Hsl.SmokeTest.Run(ProjectSettings.GlobalizePath("user://hsl-smoke"), log);
        foreach (var l in log) GD.Print("[HSL] " + l);
        Report = string.Join("\n", log);
        GD.Print(Passed ? "[HSL] SMOKE TEST: LOLOS" : "[HSL] SMOKE TEST: GAGAL");
    }
}
