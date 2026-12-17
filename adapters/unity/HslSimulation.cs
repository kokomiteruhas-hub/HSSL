// Adapter Unity (juga berlaku untuk Godot .NET). BELUM DIKOMPILASI/DIUJI di Unity.
// Letakkan hsl_api.dll di Assets/Plugins/x86_64/.
using System;
using System.Runtime.InteropServices;
using System.Text;

namespace Hsl
{
    public sealed class Simulation : IDisposable
    {
        private const string Lib = "hsl_api";
        [DllImport(Lib, CallingConvention = CallingConvention.Cdecl)] private static extern IntPtr hsl_create(byte[] saveRoot);
        [DllImport(Lib, CallingConvention = CallingConvention.Cdecl)] private static extern IntPtr hsl_call(IntPtr handle, byte[] request);
        [DllImport(Lib, CallingConvention = CallingConvention.Cdecl)] private static extern void hsl_free_string(IntPtr s);
        [DllImport(Lib, CallingConvention = CallingConvention.Cdecl)] private static extern void hsl_destroy(IntPtr handle);

        private IntPtr _handle;
        private static byte[] Utf8(string s) => Encoding.UTF8.GetBytes(s + "\0");

        public Simulation(string saveRoot) { _handle = hsl_create(Utf8(saveRoot)); }

        /// <summary>Kirim permintaan JSON, terima respons JSON (lihat documentation/API.md).</summary>
        public string Call(string requestJson)
        {
            if (_handle == IntPtr.Zero) throw new ObjectDisposedException(nameof(Simulation));
            IntPtr raw = hsl_call(_handle, Utf8(requestJson));
            try { return Marshal.PtrToStringUTF8(raw); }
            finally { hsl_free_string(raw); }
        }

        public void Dispose()
        {
            if (_handle != IntPtr.Zero) { hsl_destroy(_handle); _handle = IntPtr.Zero; }
        }
    }
}
