using System;
using System.Diagnostics;
using System.Runtime.InteropServices;
using System.Threading;

namespace KChildAttach
{
    /// <summary>
    /// 起動直後の子プロセスを、exeのエントリ ポイントまで進めて止める。
    /// ntdllは初期化の途中でデバッガーが付いていると、自分でint 3を実行する(LdrpDoDebuggerBreak)。
    /// 後からアタッチしたVSはこれを普通のブレークとして表示してしまうので、初期化が終わってからアタッチする。
    /// </summary>
    internal static class StartupHold
    {
        internal enum Result
        {
            AlreadyStarted,   // 初期化は終わっていた。そのままアタッチしてよい
            Held,             // エントリ ポイントで止めた
            TimedOut,         // 時間内にエントリ ポイントに着かなかった
            Unsupported,      // 32ビットのプロセスや、メモリを読み書きできないプロセス
        }

        private const uint ProcessAccess = 0x0008 | 0x0010 | 0x0020 | 0x0400 | 0x0800;   // VM_OPERATION, VM_READ, VM_WRITE, QUERY_INFORMATION, SUSPEND_RESUME
        private const uint ThreadGetContext = 0x0008;
        private const uint SnapThread = 0x4;

        // x64のPEBの中の位置
        private const int PebImageBase = 0x10;
        private const int PebLdr = 0x18;
        private const int PebCrossProcessFlags = 0x50;
        private const int ProcessInitializing = 0x2;

        // x64のCONTEXT
        private const int ContextSize = 1232;
        private const int ContextFlagsOffset = 0x30;
        private const int ContextRipOffset = 0xF8;
        private const int ContextControl = 0x100001;

        private static readonly byte[] JumpToSelf = { 0xEB, 0xFE };

        [StructLayout(LayoutKind.Sequential)]
        private struct ProcessBasicInformation
        {
            public IntPtr ExitStatus;
            public IntPtr PebBaseAddress;
            public IntPtr AffinityMask;
            public IntPtr BasePriority;
            public IntPtr UniqueProcessId;
            public IntPtr ParentProcessId;
        }

        [StructLayout(LayoutKind.Sequential)]
        private struct ThreadEntry32
        {
            public uint Size;
            public uint Usage;
            public uint ThreadId;
            public uint OwnerProcessId;
            public int BasePriority;
            public int DeltaPriority;
            public uint Flags;
        }

        [DllImport("kernel32.dll")] private static extern IntPtr OpenProcess(uint access, bool inherit, int pid);
        [DllImport("kernel32.dll")] private static extern IntPtr OpenThread(uint access, bool inherit, uint tid);
        [DllImport("kernel32.dll")] private static extern bool CloseHandle(IntPtr handle);
        [DllImport("kernel32.dll")] private static extern bool IsWow64Process(IntPtr process, out bool wow64);
        [DllImport("kernel32.dll")] private static extern bool GetExitCodeProcess(IntPtr process, out uint code);
        [DllImport("kernel32.dll")] private static extern bool ReadProcessMemory(IntPtr process, IntPtr address, byte[] buffer, IntPtr size, out IntPtr done);
        [DllImport("kernel32.dll")] private static extern bool WriteProcessMemory(IntPtr process, IntPtr address, byte[] buffer, IntPtr size, out IntPtr done);
        [DllImport("kernel32.dll")] private static extern bool FlushInstructionCache(IntPtr process, IntPtr address, IntPtr size);
        [DllImport("kernel32.dll")] private static extern bool GetThreadContext(IntPtr thread, IntPtr context);
        [DllImport("kernel32.dll")] private static extern IntPtr CreateToolhelp32Snapshot(uint flags, uint pid);
        [DllImport("kernel32.dll")] private static extern bool Thread32First(IntPtr snap, ref ThreadEntry32 entry);
        [DllImport("kernel32.dll")] private static extern bool Thread32Next(IntPtr snap, ref ThreadEntry32 entry);
        [DllImport("ntdll.dll")] private static extern int NtQueryInformationProcess(IntPtr process, int cls, out ProcessBasicInformation info, int size, out int returned);
        [DllImport("ntdll.dll")] private static extern int NtSuspendProcess(IntPtr process);
        [DllImport("ntdll.dll")] private static extern int NtResumeProcess(IntPtr process);

        /// <summary>
        /// Native.Suspendで止めたプロセスを、エントリ ポイントまで進める。戻ったときも、呼ぶ前と同じ一時停止の状態になっている。
        /// エントリ ポイントを一時的に「自分自身へのジャンプ」に書き換えて待ち、着いたら元のバイトに戻す。
        /// </summary>
        public static Result RunToEntryPoint(int pid, int timeoutMs)
        {
            IntPtr process = OpenProcess(ProcessAccess, false, pid);
            if (process == IntPtr.Zero) return Result.Unsupported;
            try
            {
                IntPtr peb;
                if (!TryGetPeb(process, out peb)) return Result.Unsupported;
                bool initializing;
                if (!TryReadInitializing(process, peb, out initializing)) return Result.Unsupported;
                if (!initializing) return Result.AlreadyStarted;

                IntPtr entry;
                if (!TryGetEntryPoint(process, peb, out entry)) return Result.Unsupported;
                byte[] original = Read(process, entry, JumpToSelf.Length);
                if (original == null || !Write(process, entry, JumpToSelf)) return Result.Unsupported;

                try
                {
                    var elapsed = Stopwatch.StartNew();
                    while (elapsed.ElapsedMilliseconds < timeoutMs)
                    {
                        NtResumeProcess(process);
                        Thread.Sleep(1);
                        if (NtSuspendProcess(process) != 0 || HasExited(process)) return Result.Unsupported;
                        if (AnyThreadAt(pid, entry)) return Result.Held;
                    }
                    return Result.TimedOut;
                }
                finally { Write(process, entry, original); }
            }
            finally { CloseHandle(process); }
        }

        /// <summary>プロセスを止めずに、ntdllの初期化が終わるのを待つ。「アタッチが終わるまで止める」がオフのときに使う。</summary>
        public static Result WaitInitialized(int pid, int timeoutMs)
        {
            IntPtr process = OpenProcess(ProcessAccess, false, pid);
            if (process == IntPtr.Zero) return Result.Unsupported;
            try
            {
                IntPtr peb;
                if (!TryGetPeb(process, out peb)) return Result.Unsupported;
                var elapsed = Stopwatch.StartNew();
                while (elapsed.ElapsedMilliseconds < timeoutMs)
                {
                    bool initializing;
                    if (HasExited(process) || !TryReadInitializing(process, peb, out initializing)) return Result.Unsupported;
                    if (!initializing) return Result.AlreadyStarted;
                    Thread.Sleep(1);
                }
                return Result.TimedOut;
            }
            finally { CloseHandle(process); }
        }

        private static bool TryGetPeb(IntPtr process, out IntPtr peb)
        {
            peb = IntPtr.Zero;
            bool wow64;
            if (IntPtr.Size != 8 || !IsWow64Process(process, out wow64) || wow64) return false;
            ProcessBasicInformation info;
            int returned;
            if (NtQueryInformationProcess(process, 0, out info, Marshal.SizeOf(typeof(ProcessBasicInformation)), out returned) != 0) return false;
            peb = info.PebBaseAddress;
            return peb != IntPtr.Zero;
        }

        /// <summary>Ldrがまだ空か、初期化中のフラグが立っていれば、ntdllの初期化は終わっていない。</summary>
        private static bool TryReadInitializing(IntPtr process, IntPtr peb, out bool initializing)
        {
            initializing = false;
            byte[] data = Read(process, peb, PebCrossProcessFlags + 4);
            if (data == null) return false;
            initializing = BitConverter.ToInt64(data, PebLdr) == 0 ||
                           (BitConverter.ToInt32(data, PebCrossProcessFlags) & ProcessInitializing) != 0;
            return true;
        }

        private static bool TryGetEntryPoint(IntPtr process, IntPtr peb, out IntPtr entry)
        {
            entry = IntPtr.Zero;
            byte[] data = Read(process, IntPtr.Add(peb, PebImageBase), 8);
            if (data == null) return false;
            var image = new IntPtr(BitConverter.ToInt64(data, 0));
            data = Read(process, IntPtr.Add(image, 0x3C), 4);
            if (data == null) return false;
            data = Read(process, IntPtr.Add(image, BitConverter.ToInt32(data, 0) + 24 + 16), 4);   // AddressOfEntryPoint
            if (data == null) return false;
            int rva = BitConverter.ToInt32(data, 0);
            if (rva == 0) return false;
            entry = IntPtr.Add(image, rva);
            return true;
        }

        private static bool AnyThreadAt(int pid, IntPtr address)
        {
            IntPtr snap = CreateToolhelp32Snapshot(SnapThread, 0);
            if (snap == IntPtr.Zero || snap == new IntPtr(-1)) return false;
            IntPtr memory = Marshal.AllocHGlobal(ContextSize + 16);
            try
            {
                var context = new IntPtr((memory.ToInt64() + 15) & ~15L);   // CONTEXTは16バイト境界に置く
                var item = new ThreadEntry32 { Size = (uint)Marshal.SizeOf(typeof(ThreadEntry32)) };
                for (bool ok = Thread32First(snap, ref item); ok; ok = Thread32Next(snap, ref item))
                {
                    if (item.OwnerProcessId != (uint)pid) continue;
                    IntPtr thread = OpenThread(ThreadGetContext, false, item.ThreadId);
                    if (thread == IntPtr.Zero) continue;
                    try
                    {
                        Marshal.WriteInt32(context, ContextFlagsOffset, ContextControl);
                        if (GetThreadContext(thread, context) && Marshal.ReadIntPtr(context, ContextRipOffset) == address) return true;
                    }
                    finally { CloseHandle(thread); }
                }
                return false;
            }
            finally
            {
                Marshal.FreeHGlobal(memory);
                CloseHandle(snap);
            }
        }

        private static bool HasExited(IntPtr process)
        {
            uint code;
            return !GetExitCodeProcess(process, out code) || code != 259;   // STILL_ACTIVE
        }

        private static byte[] Read(IntPtr process, IntPtr address, int size)
        {
            var buffer = new byte[size];
            IntPtr done;
            return ReadProcessMemory(process, address, buffer, new IntPtr(size), out done) && done.ToInt64() == size ? buffer : null;
        }

        private static bool Write(IntPtr process, IntPtr address, byte[] data)
        {
            IntPtr done;
            bool ok = WriteProcessMemory(process, address, data, new IntPtr(data.Length), out done) && done.ToInt64() == data.Length;
            FlushInstructionCache(process, address, new IntPtr(data.Length));
            return ok;
        }
    }
}
