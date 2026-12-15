using System;
using System.Collections.Generic;
using System.IO;
using System.Runtime.InteropServices;
using System.Text;

namespace KChildAttach
{
    /// <summary>プロセスの一覧・一時停止・再開など、Win32 を呼ぶ部分。</summary>
    internal static class Native
    {
        internal struct Entry
        {
            public int Pid;
            public int ParentPid;
            public string Name;   // exe のファイル名(パスなし)
        }

        private const uint TH32CS_SNAPPROCESS = 0x2;
        private const uint PROCESS_SUSPEND_RESUME = 0x0800;
        private const uint PROCESS_QUERY_LIMITED_INFORMATION = 0x1000;

        [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)]
        private struct PROCESSENTRY32
        {
            public uint dwSize;
            public uint cntUsage;
            public uint th32ProcessID;
            public UIntPtr th32DefaultHeapID;
            public uint th32ModuleID;
            public uint cntThreads;
            public uint th32ParentProcessID;
            public int pcPriClassBase;
            public uint dwFlags;
            [MarshalAs(UnmanagedType.ByValTStr, SizeConst = 260)]
            public string szExeFile;
        }

        [DllImport("kernel32.dll", SetLastError = true)]
        private static extern IntPtr CreateToolhelp32Snapshot(uint flags, uint pid);

        [DllImport("kernel32.dll", CharSet = CharSet.Unicode)]
        private static extern bool Process32FirstW(IntPtr snap, ref PROCESSENTRY32 entry);

        [DllImport("kernel32.dll", CharSet = CharSet.Unicode)]
        private static extern bool Process32NextW(IntPtr snap, ref PROCESSENTRY32 entry);

        [DllImport("kernel32.dll", SetLastError = true)]
        private static extern IntPtr OpenProcess(uint access, bool inherit, int pid);

        [DllImport("kernel32.dll")]
        private static extern bool CloseHandle(IntPtr handle);

        [DllImport("kernel32.dll")]
        private static extern bool GetProcessTimes(IntPtr process, out long creation, out long exit, out long kernel, out long user);

        [DllImport("kernel32.dll", CharSet = CharSet.Unicode)]
        private static extern bool QueryFullProcessImageNameW(IntPtr process, uint flags, StringBuilder name, ref int size);

        [DllImport("ntdll.dll")]
        private static extern int NtSuspendProcess(IntPtr process);

        [DllImport("ntdll.dll")]
        private static extern int NtResumeProcess(IntPtr process);

        /// <summary>いま動いているプロセスの一覧(PID・親の PID・exe 名)。</summary>
        public static List<Entry> Snapshot()
        {
            var list = new List<Entry>(256);
            IntPtr snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
            if (snap == IntPtr.Zero || snap == new IntPtr(-1)) return list;
            try
            {
                var e = new PROCESSENTRY32 { dwSize = (uint)Marshal.SizeOf(typeof(PROCESSENTRY32)) };
                for (bool ok = Process32FirstW(snap, ref e); ok; ok = Process32NextW(snap, ref e))
                {
                    list.Add(new Entry { Pid = (int)e.th32ProcessID, ParentPid = (int)e.th32ParentProcessID, Name = e.szExeFile });
                }
            }
            finally { CloseHandle(snap); }
            return list;
        }

        /// <summary>プロセスが作られた時刻(FILETIME)。取れないときは 0。PID の使い回しを見分けるのに使う。</summary>
        public static long GetCreationTime(int pid)
        {
            IntPtr h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid);
            if (h == IntPtr.Zero) return 0;
            try
            {
                long c, e, k, u;
                return GetProcessTimes(h, out c, out e, out k, out u) ? c : 0;
            }
            finally { CloseHandle(h); }
        }

        /// <summary>exe のフルパス。取れないとき(権限が足りないなど)は null。</summary>
        public static string GetImagePath(int pid)
        {
            IntPtr h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid);
            if (h == IntPtr.Zero) return null;
            try
            {
                var sb = new StringBuilder(1024);
                int size = sb.Capacity;
                return QueryFullProcessImageNameW(h, 0, sb, ref size) ? sb.ToString() : null;
            }
            finally { CloseHandle(h); }
        }

        /// <summary>プロセス全体を一時停止する。戻り値のハンドルを、Resume に渡して再開する。失敗したら IntPtr.Zero。</summary>
        public static IntPtr Suspend(int pid)
        {
            IntPtr h = OpenProcess(PROCESS_SUSPEND_RESUME, false, pid);
            if (h == IntPtr.Zero) return IntPtr.Zero;
            if (NtSuspendProcess(h) != 0) { CloseHandle(h); return IntPtr.Zero; }
            return h;
        }

        public static void Resume(IntPtr handle)
        {
            if (handle == IntPtr.Zero) return;
            NtResumeProcess(handle);
            CloseHandle(handle);
        }

        /// <summary>
        /// PE ファイルが .NET(マネージド)かどうか。オプション ヘッダーの 14 番目のデータ ディレクトリ(CLR ヘッダー)が空でなければ .NET。
        /// 読めないときは false(ネイティブとして扱う)。
        /// </summary>
        public static bool IsManaged(string path)
        {
            try
            {
                using (var fs = new FileStream(path, FileMode.Open, FileAccess.Read, FileShare.ReadWrite | FileShare.Delete))
                using (var br = new BinaryReader(fs))
                {
                    if (fs.Length < 0x40 || br.ReadUInt16() != 0x5A4D) return false;   // "MZ"
                    fs.Position = 0x3C;
                    int pe = br.ReadInt32();
                    fs.Position = pe;
                    if (br.ReadUInt32() != 0x00004550) return false;                   // "PE\0\0"
                    fs.Position = pe + 24;                                             // オプション ヘッダーの先頭
                    ushort magic = br.ReadUInt16();
                    int dirOffset = magic == 0x20B ? 112 : 96;                         // PE32+ は 112、PE32 は 96
                    fs.Position = pe + 24 + dirOffset + 14 * 8;
                    return br.ReadUInt32() != 0;
                }
            }
            catch { return false; }
        }
    }
}
