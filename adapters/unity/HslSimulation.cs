// Adapter C# (Unity, Godot .NET). STATUS: Written. Belum dikompilasi atau diuji di Unity/Godot (lihat documentation/SDK.md).
// Taruh hsl_api.dll (Windows) / libhsl_api.so (Linux/Android) / libhsl_api.dylib (macOS) di folder plugin engine.
using System;
using System.Runtime.InteropServices;
using System.Text;

namespace Hsl
{
    public sealed class HslException : Exception { public HslException(string m) : base(m) { } }

    public sealed class Simulation : IDisposable
    {
        private const string Lib = "hsl_api";
        [DllImport(Lib, CallingConvention = CallingConvention.Cdecl)] private static extern IntPtr hsl_create(byte[] saveRoot);
        [DllImport(Lib, CallingConvention = CallingConvention.Cdecl)] private static extern IntPtr hsl_call(IntPtr handle, byte[] request);
        [DllImport(Lib, CallingConvention = CallingConvention.Cdecl)] private static extern void hsl_free_string(IntPtr s);
        [DllImport(Lib, CallingConvention = CallingConvention.Cdecl)] private static extern void hsl_destroy(IntPtr handle);
        [DllImport(Lib, CallingConvention = CallingConvention.Cdecl)] private static extern IntPtr hsl_abi_version();

        private IntPtr _handle;
        private readonly object _gate = new object();
        private static byte[] Utf8(string s) => Encoding.UTF8.GetBytes(s + "\0");

        // Dekode UTF-8 manual agar jalan di runtime lama (tanpa Marshal.PtrToStringUTF8).
        private static string ReadUtf8(IntPtr p)
        {
            if (p == IntPtr.Zero) return "";
            int n = 0;
            while (Marshal.ReadByte(p, n) != 0) n++;
            byte[] b = new byte[n];
            Marshal.Copy(p, b, 0, n);
            return Encoding.UTF8.GetString(b);
        }

        /// <summary>Versi kontrak C ABI pada library yang termuat (mis. "1.0").</summary>
        public static string AbiVersion() => ReadUtf8(hsl_abi_version());

        public Simulation(string saveRoot) { _handle = hsl_create(Utf8(saveRoot)); }

        /// <summary>Kirim permintaan JSON, terima respons JSON mentah (lihat documentation/API.md).</summary>
        public string Call(string requestJson)
        {
            lock (_gate)
            {
                if (_handle == IntPtr.Zero) throw new ObjectDisposedException(nameof(Simulation));
                IntPtr raw = hsl_call(_handle, Utf8(requestJson));
                try { return ReadUtf8(raw); }
                finally { hsl_free_string(raw); }
            }
        }

        /// <summary>Seperti Call, tetapi melempar HslException bila respons {"ok":false}.</summary>
        public string CallOrThrow(string requestJson)
        {
            string r = Call(requestJson);
            if (r.IndexOf("\"ok\":true", StringComparison.Ordinal) < 0) throw new HslException(r);
            return r;
        }

        /// <summary>Pilih ucapan NPC (op dialogue_say). Pustaka harus sudah diimpor dengan ImportDialogue. flagsJson contoh: {"quest":true}.</summary>
        public string DialogueSay(string library, int speaker, int listener, string topic = null, string flagsJson = "{}")
        {
            string t = topic == null ? "" : ",\"topic\":\"" + topic.Replace("\"", "") + "\"";
            return CallOrThrow("{\"op\":\"dialogue_say\",\"library\":\"" + library + "\",\"speaker\":" + speaker + ",\"listener\":" + listener + t + ",\"flags\":" + flagsJson + "}");
        }

        /// <summary>Impor pustaka dialog (JSON isi berkas) ke sesi ini.</summary>
        public string ImportDialogue(string libraryJson) => CallOrThrow("{\"op\":\"dialogue_import\",\"library\":" + libraryJson + "}");

        public void Dispose()
        {
            lock (_gate)
            {
                if (_handle != IntPtr.Zero) { hsl_destroy(_handle); _handle = IntPtr.Zero; }
            }
        }
    }

    /// <summary>Uji asap tanpa framework uji: kembalikan daftar baris hasil; false bila ada yang gagal.</summary>
    public static class SmokeTest
    {
        public static bool Run(string saveRoot, System.Collections.Generic.List<string> log)
        {
            bool all = true;
            void Check(bool ok, string name) { log.Add((ok ? "ok: " : "GAGAL: ") + name); if (!ok) all = false; }
            try
            {
                Check(Simulation.AbiVersion() == "1.0", "versi ABI 1.0");
                using (var s = new Simulation(saveRoot))
                {
                    Check(s.Call("{\"op\":\"create\",\"seed\":7,\"config\":{\"population\":30}}").Contains("\"ok\":true"), "create");
                    Check(s.Call("{\"op\":\"step\",\"hours\":48}").Contains("\"ok\":true"), "step 48 jam");
                    string p = s.Call("{\"op\":\"player_create\",\"name\":\"Uji\",\"gender\":\"L\",\"attracted_to\":\"P\",\"age\":25,\"location\":\"taman\"}");
                    Check(p.Contains("\"ok\":true"), "player_create");
                    Check(s.Call("{\"op\":\"save\",\"slot\":\"smoke\"}").Contains("\"ok\":true"), "save");
                    Check(s.Call("{\"op\":\"load\",\"slot\":\"smoke\"}").Contains("\"ok\":true"), "load");
                    Check(s.Call("{\"op\":\"integrity\"}").Contains("\"ok\":true"), "integrity");
                    Check(!s.Call("{\"op\":\"tidak_ada\"}").Contains("\"ok\":true"), "op tidak dikenal ditolak");
                }
            }
            catch (Exception e) { Check(false, "pengecualian: " + e.Message); }
            return all;
        }
    }
}
