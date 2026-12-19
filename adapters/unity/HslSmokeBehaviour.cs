// Unity: tempel ke GameObject mana pun lalu Play. Hasil ada di Console. STATUS: Written, belum diuji di Unity.
using System.Collections.Generic;
using UnityEngine;

public class HslSmokeBehaviour : MonoBehaviour
{
    void Start()
    {
        var log = new List<string>();
        bool ok = Hsl.SmokeTest.Run(System.IO.Path.Combine(Application.persistentDataPath, "hsl-smoke"), log);
        foreach (var l in log) Debug.Log("[HSL] " + l);
        Debug.Log(ok ? "[HSL] SMOKE TEST: LOLOS" : "[HSL] SMOKE TEST: GAGAL");
    }
}
