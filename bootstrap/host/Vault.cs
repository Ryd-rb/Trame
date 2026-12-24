// Private trusted-host storage. No worker, generated program, compiler
// executable or checker links against this adapter. The schema, role
// numbers and authenticated field boundaries match trame.vault/1.
using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Runtime.InteropServices;
using System.Security.Cryptography;
using System.Text;
using System.Text.RegularExpressions;

namespace Trame.Storage
{
    internal static class Sql
    {
        const string Library = "winsqlite3.dll";
        const CallingConvention Call = CallingConvention.Cdecl;
        [DefaultDllImportSearchPaths(DllImportSearchPath.System32)]
        [DllImport(Library, CallingConvention=Call)] internal static extern int sqlite3_open_v2(byte[] path, out IntPtr db, int flags, IntPtr vfs);
        [DefaultDllImportSearchPaths(DllImportSearchPath.System32)]
        [DllImport(Library, CallingConvention=Call)] internal static extern int sqlite3_close_v2(IntPtr db);
        [DefaultDllImportSearchPaths(DllImportSearchPath.System32)]
        [DllImport(Library, CallingConvention=Call)] internal static extern int sqlite3_busy_timeout(IntPtr db, int ms);
        [DefaultDllImportSearchPaths(DllImportSearchPath.System32)]
        [DllImport(Library, CallingConvention=Call)] internal static extern int sqlite3_prepare_v2(IntPtr db, byte[] sql, int n, out IntPtr statement, IntPtr tail);
        [DefaultDllImportSearchPaths(DllImportSearchPath.System32)]
        [DllImport(Library, CallingConvention=Call)] internal static extern int sqlite3_bind_text(IntPtr statement, int i, byte[] text, int length, IntPtr destructor);
        [DefaultDllImportSearchPaths(DllImportSearchPath.System32)]
        [DllImport(Library, CallingConvention=Call)] internal static extern int sqlite3_bind_blob(IntPtr statement, int i, byte[] data, int length, IntPtr destructor);
        [DefaultDllImportSearchPaths(DllImportSearchPath.System32)]
        [DllImport(Library, CallingConvention=Call)] internal static extern int sqlite3_bind_int64(IntPtr statement, int i, long number);
        [DefaultDllImportSearchPaths(DllImportSearchPath.System32)]
        [DllImport(Library, CallingConvention=Call)] internal static extern int sqlite3_step(IntPtr statement);
        [DefaultDllImportSearchPaths(DllImportSearchPath.System32)]
        [DllImport(Library, CallingConvention=Call)] internal static extern int sqlite3_finalize(IntPtr statement);
        [DefaultDllImportSearchPaths(DllImportSearchPath.System32)]
        [DllImport(Library, CallingConvention=Call)] internal static extern int sqlite3_column_type(IntPtr statement, int i);
        [DefaultDllImportSearchPaths(DllImportSearchPath.System32)]
        [DllImport(Library, CallingConvention=Call)] internal static extern int sqlite3_column_count(IntPtr statement);
        [DefaultDllImportSearchPaths(DllImportSearchPath.System32)]
        [DllImport(Library, CallingConvention=Call)] internal static extern IntPtr sqlite3_column_blob(IntPtr statement, int i);
        [DefaultDllImportSearchPaths(DllImportSearchPath.System32)]
        [DllImport(Library, CallingConvention=Call)] internal static extern int sqlite3_column_bytes(IntPtr statement, int i);
        [DefaultDllImportSearchPaths(DllImportSearchPath.System32)]
        [DllImport(Library, CallingConvention=Call)] internal static extern long sqlite3_column_int64(IntPtr statement, int i);
        [DefaultDllImportSearchPaths(DllImportSearchPath.System32)]
        [DllImport(Library, CallingConvention=Call)] internal static extern int sqlite3_changes(IntPtr db);

        internal static void Verify(int rc)
        {
            if (rc != 0) throw new IOException("Private storage error " + rc);
        }
        static readonly UTF8Encoding Utf8 = new UTF8Encoding(false, true);
        internal static byte[] Text(string s) => Utf8.GetBytes(s + "\0");

        internal static List<object[]> Query(IntPtr db, string sql, params object[] args)
        {
            Verify(sqlite3_prepare_v2(db, Text(sql), -1, out var stmt, IntPtr.Zero));
            try {
                for (int j = 0; j < args.Length; j++) {
                    var copy = new IntPtr(-1);
                    int i = j + 1;
                    if (args[j] is string text) {
                        var s = Text(text);
                        Verify(sqlite3_bind_text(stmt, i, s, s.Length - 1, copy));
                    } else if (args[j] is byte[] data) {
                        Verify(sqlite3_bind_blob(stmt, i, data.Length == 0 ? new byte[1] : data, data.Length, copy));
                    } else {
                        Verify(sqlite3_bind_int64(stmt, i, Convert.ToInt64(args[j])));
                    }
                }
                var rows = new List<object[]>();
                for (;;) {
                    int rc = sqlite3_step(stmt);
                    if (rc == 101) return rows;
                    if (rc != 100) throw new IOException("Private transaction failed " + rc);
                    var row = new object[sqlite3_column_count(stmt)];
                    for (int i = 0; i < row.Length; i++) {
                        int type = sqlite3_column_type(stmt, i);
                        if (type == 1) { row[i] = sqlite3_column_int64(stmt, i); continue; }
                        if (type != 3 && type != 4) throw new InvalidDataException("Column type");
                        var raw = sqlite3_column_blob(stmt, i);
                        int size = sqlite3_column_bytes(stmt, i);
                        if (size < 0 || (raw == IntPtr.Zero && size != 0)) throw new InvalidDataException();
                        var data = new byte[size];
                        if (size > 0) Marshal.Copy(raw, data, 0, size);
                        row[i] = type == 3 ? (object)Utf8.GetString(data) : data;
                    }
                    rows.Add(row);
                }
            } finally { sqlite3_finalize(stmt); }
        }
    }

    // Read one ordinary column under a single read-only transaction.
    // The projected rows, including duplicates, are the entire grant.
    public static class ScopeInputs
    {
        public static byte[] Project(string file, string table = "build_inputs", string column = "k")
        {
            foreach (var id in new [] {table, column})
                if (!Regex.IsMatch(id, @"\A[A-Za-z_][A-Za-z0-9_]{0,62}\z"))
                    throw new ArgumentException("Expected a simple identifier");
            if (table.StartsWith("sqlite_", StringComparison.OrdinalIgnoreCase) || !Path.IsPathFullyQualified(file)
                || file.IndexOf('\0') >= 0) throw new ArgumentException();
            file = Path.GetFullPath(file);
            for (var p = file; p != null; p = Path.GetDirectoryName(p))
                if ((File.GetAttributes(p) & FileAttributes.ReparsePoint) != 0) throw new UnauthorizedAccessException();
            IntPtr db = IntPtr.Zero;
            try {
                Sql.Verify(Sql.sqlite3_open_v2(Sql.Text(file), out db, 0x01040001, IntPtr.Zero));
                Sql.Verify(Sql.sqlite3_busy_timeout(db, 5000));
                Sql.Query(db, "PRAGMA trusted_schema=OFF");
                Sql.Query(db, "PRAGMA query_only=ON");
                Sql.Query(db, "BEGIN");
                if ((long)Sql.Query(db, "PRAGMA trusted_schema").Single()[0] != 0 ||
                    (long)Sql.Query(db, "PRAGMA query_only").Single()[0] != 1 ||
                    Sql.Query(db, "SELECT type FROM pragma_table_list WHERE schema='main' AND name=? AND type='table'", table).Count != 1 ||
                    Sql.Query(db, "SELECT name FROM pragma_table_xinfo(?, 'main') WHERE name=? AND hidden=0", table, column).Count != 1)
                    throw new InvalidDataException("Expected an ordinary table and column");
                string select = "SELECT \"" + column + "\" FROM main.\"" + table + "\"";
                Sql.Verify(Sql.sqlite3_prepare_v2(db, Sql.Text(select), -1, out var stmt, IntPtr.Zero));
                var text = new StringBuilder("!1 [");
                int rows = 0;
                try {
                    for (;;) {
                        int code = Sql.sqlite3_step(stmt);
                        if (code == 101) break;
                        if (code != 100 || Sql.sqlite3_column_type(stmt, 0) != 1 || rows == 1000000)
                            throw new InvalidDataException("Expected a bounded integer projection");
                        long k = Sql.sqlite3_column_int64(stmt, 0);
                        if (k < 0 || k > 65535) throw new InvalidDataException("Input outside u16");
                        if (rows++ > 0) text.Append(' ');
                        text.Append(k.ToString(System.Globalization.CultureInfo.InvariantCulture));
                    }
                } finally { Sql.sqlite3_finalize(stmt); }
                if (rows == 0) throw new InvalidDataException("Empty snapshot");
                Sql.Query(db, "COMMIT");
                return Encoding.ASCII.GetBytes(text.Append(']').ToString());
            } finally { if (db != IntPtr.Zero) Sql.sqlite3_close_v2(db); }
        }
    }

    public enum Mode : byte { Example, Ordinary, Trial }
    public enum Role : byte {
        Intake = 1, Author, Critic, Alignment, Builder, Encoder, Challenger,
        Coordinator, Checker, Replay, Scorer, Publisher, Example
    }
    public enum Phase : byte { Open, Prepared, Installed, Cancelled, Withdrawn }
    public sealed record Pin(string Name, uint Bytes, string Sha256) {
        public static Pin Of(string name, byte[] data) {
            Rights.Name(name);
            return new Pin(name, checked((uint)data.Length), Convert.ToHexString(SHA256.HashData(data)).ToLowerInvariant());
        }
    }
    public sealed record Attempt(string Id, string Destination, Mode Mode, uint Epoch);
    public sealed record Ticket(Attempt Run, Pin Manifest, string Seal);
    public sealed class ObjectCopy
    {
        public Pin Pin { get; }
        public Role Role { get; }
        readonly byte[] data;
        public byte[] Read() => (byte[])data.Clone();
        internal ObjectCopy(Pin pin, Role role, byte[] contents) { Pin = pin; Role = role; data = contents; }
    }
    public sealed class Snapshot
    {
        readonly SortedDictionary<string,ObjectCopy> items = new(StringComparer.Ordinal);
        internal void Add(ObjectCopy item) => items.Add(item.Pin.Name, item);
        public ObjectCopy Get(string name) => items[name];
        public IEnumerable<ObjectCopy> All => items.Values;
        public Pin[] Pins => items.Values.Select(x => x.Pin).ToArray();
    }
    public sealed record Installation(Ticket Ticket, Snapshot Objects);

    internal static class Rights
    {
        internal static void Name(string name) {
            if (!Regex.IsMatch(name, @"\A[a-z0-9][a-z0-9._-]{0,95}\z", RegexOptions.CultureInvariant))
                throw new ArgumentException("Expected role identifier");
        }
        internal static Role Writer(string n, Mode mode) {
            Name(n);
            Role actor = n switch {
                "objective" or "history" or "intake-log" or "provenance" => Role.Intake,
                _ when n.StartsWith("objective.", StringComparison.Ordinal) || n.StartsWith("clarification.", StringComparison.Ordinal) => Role.Intake,
                "translation" or "author-clauses" or "author-reply" => Role.Author,
                "independent" or "critic-clauses" or "challenge-log" or "critic-reply" => Role.Critic,
                "contract" or "review" or "alignment" => Role.Alignment,
                "source" or "derivations" or "tests" or "builder-reply" => Role.Builder,
                "preopt" or "postopt" or "target" or "binary" => Role.Encoder,
                "challenge-results" or "challenge-tests" or "challenger-reply" or "mutations" => Role.Challenger,
                "policy" or "request" or "tools" or "model" or "environment" or "compiler" or "runner"
                    or "checker" or "generator" or "generation-log" or "test-plan" or "semantics"
                    or "constraints" or "regressions" or "stop" or "evidence" => Role.Coordinator,
                _ when n.StartsWith("job.", StringComparison.Ordinal) || n.StartsWith("attempt.", StringComparison.Ordinal) => Role.Coordinator,
                "source-stream" or "preopt-stream" or "postopt-stream" or "target-stream" or "binary-stream" or "verdict" => Role.Checker,
                "replay" => Role.Replay, "trial" => Role.Scorer, "admission" or "manifest" => Role.Publisher,
                _ => throw new UnauthorizedAccessException()
            };
            if (mode == Mode.Example && actor == Role.Intake) return Role.Example;
            if ((mode == Mode.Example && actor == Role.Publisher) || (mode != Mode.Trial && actor == Role.Scorer))
                throw new UnauthorizedAccessException();
            return actor;
        }
        static bool Indexed(string name, string prefix, uint least) {
            if (!name.StartsWith(prefix, StringComparison.Ordinal)) return false;
            string tail = name.Substring(prefix.Length);
            return uint.TryParse(tail, out uint id) && id >= least && id.ToString(System.Globalization.CultureInfo.InvariantCulture) == tail;
        }
        internal static bool Reads(Role role, string name) {
            Name(name);
            bool context = Indexed(name, "objective.", 0) || Indexed(name, "clarification.", 1);
            return role switch {
                Role.Author or Role.Critic => context || name is "objective" or "history" or "semantics",
                Role.Builder => name is "contract" or "semantics" or "constraints" or "regressions",
                Role.Encoder => name == "source",
                Role.Challenger => context || name is "objective" or "history" or "contract" or "source" or "evidence" or "semantics",
                Role.Intake or Role.Example => name is "objective" or "history" or "intake-log" || name.StartsWith("objective.", StringComparison.Ordinal),
                Role.Alignment => context || name is "objective" or "history" or "semantics" or "translation" or "author-clauses"
                    or "independent" or "critic-clauses" or "challenge-log" or "author-reply" or "critic-reply",
                Role.Scorer => name is "request" or "verdict" or "binary" or "replay" or "policy" or "objective"
                    or "source-stream" or "preopt-stream" or "postopt-stream" or "target-stream" or "binary-stream",
                Role.Checker or Role.Replay => name is not ("trial" or "admission" or "manifest"),
                Role.Coordinator => name != "trial",
                Role.Publisher => true,
                _ => false
            };
        }
    }

    // Only the trusted supervisor holds the workspace. It passes a copy of
    // approved bytes to a worker and binds that worker's response here.
    public sealed class Workspace
    {
        readonly Vault vault;
        readonly Attempt run;
        readonly Role actor;
        readonly HashSet<Pin> inputs;
        readonly HashSet<string> outputs;
        internal Workspace(Vault v, Attempt a, Role r, Pin[] read, string[] write) {
            vault = v; run = a; actor = r;
            inputs = new HashSet<Pin>(read);
            outputs = new HashSet<string>(write, StringComparer.Ordinal);
            if (!Enum.IsDefined(r) || inputs.Count != read.Length || outputs.Count != write.Length ||
                inputs.Any(x => !Rights.Reads(r, x.Name)) || outputs.Any(x => Rights.Writer(x, a.Mode) != r))
                throw new UnauthorizedAccessException();
            Snapshot();
        }
        public Snapshot Snapshot() => vault.Copy(run, inputs.ToArray());
        public byte[] Read(Pin identity) {
            if (!inputs.Contains(identity)) throw new UnauthorizedAccessException();
            return vault.Copy(run, new[]{identity}).Get(identity.Name).Read();
        }
        public Pin Put(string name, byte[] data) {
            if (!outputs.Contains(name)) throw new UnauthorizedAccessException();
            return vault.Put(run, name, actor, data);
        }
    }


    public sealed class Vault : IDisposable
    {
        readonly object sync = new object();
        readonly byte[] key;
        IntPtr db;
        bool active;
        static readonly string[] Required = {
            "objective","history","contract","review","independent","request","policy","binary",
            "verdict","provenance","replay","admission","manifest"
        };
        static void Require(bool condition) {
            if (!condition) throw new InvalidDataException("Vault identity or transaction mismatch");
        }
        static void Same(byte[] expected, byte[] actual) => Require(CryptographicOperations.FixedTimeEquals(expected, actual));
        static byte[] Ascii(string value) => Encoding.ASCII.GetBytes(value);
        static byte[] Octet(byte value) => new byte[] {value};
        byte[] Authenticate(params byte[][] data) {
            using var mac = IncrementalHash.CreateHMAC(HashAlgorithmName.SHA256, key);
            foreach (var field in data) {
                mac.AppendData(BitConverter.GetBytes((ulong)field.LongLength));
                mac.AppendData(field);
            }
            return mac.GetHashAndReset();
        }
        byte[] StateTag(Attempt a, Phase phase, byte[] seal) =>
            Authenticate(Ascii("attempt/1"), Ascii(a.Id), Ascii(a.Destination), Octet((byte)a.Mode),
                BitConverter.GetBytes(a.Epoch), Octet((byte)phase), seal);
        byte[] Origin(Attempt a, Role actor, Pin item) =>
            Authenticate(Ascii("binding/1"), Ascii(a.Id), Ascii(a.Destination), Octet((byte)a.Mode),
                BitConverter.GetBytes(a.Epoch), Octet((byte)actor), Ascii(item.Name), BitConverter.GetBytes(item.Bytes),
                Ascii(item.Sha256));
        List<object[]> Query(string command, params object[] args) => Sql.Query(db, command, args);
        void Change(string command, params object[] args) {
            Query(command, args);
            Require(Sql.sqlite3_changes(db) == 1);
        }
        T Transaction<T>(bool write, Func<T> body) {
            lock (sync) {
                if (active || db == IntPtr.Zero) throw new InvalidOperationException("Vault unavailable");
                active = true;
                try {
                    Query(write ? "BEGIN IMMEDIATE" : "BEGIN");
                    try {
                        var answer = body();
                        Query("COMMIT");
                        return answer;
                    } catch {
                        try { Query("ROLLBACK"); } catch { Close(); }
                        throw;
                    }
                } finally { active = false; }
            }
        }
        Vault(string path, byte[] secret, bool fresh) {
            if (!OperatingSystem.IsWindows() || !BitConverter.IsLittleEndian || IntPtr.Size != 8)
                throw new PlatformNotSupportedException();
            if (secret.Length != 32 || !Path.IsPathFullyQualified(path)) throw new ArgumentException();
            path = Path.GetFullPath(path);
            for (string p = Path.GetDirectoryName(path); p != null; p = Path.GetDirectoryName(p))
                if ((File.GetAttributes(p) & FileAttributes.ReparsePoint) != 0) throw new UnauthorizedAccessException();
            if (fresh) {
                using var start = File.Open(path, FileMode.CreateNew, FileAccess.Write, FileShare.None);
                start.Flush(true);
            }
            if ((File.GetAttributes(path) & (FileAttributes.Directory | FileAttributes.ReparsePoint)) != 0)
                throw new UnauthorizedAccessException();
            key = (byte[])secret.Clone();
            try {
                // read/write, private cache, no-follow. No URI parsing or implicit creation.
                Sql.Verify(Sql.sqlite3_open_v2(Sql.Text(path), out db, 0x01040002, IntPtr.Zero));
                Sql.Verify(Sql.sqlite3_busy_timeout(db, 5000));
                Query("PRAGMA trusted_schema=OFF");
                Query("PRAGMA foreign_keys=ON");
                Query("PRAGMA synchronous=FULL");
                Require((long)Query("PRAGMA trusted_schema").Single()[0] == 0 &&
                        (long)Query("PRAGMA foreign_keys").Single()[0] == 1 &&
                        (long)Query("PRAGMA synchronous").Single()[0] == 2);
                Transaction(fresh, () => {
                    var proof = Authenticate(Ascii("trame.vault/1"));
                    if (fresh) {
                        Query("CREATE TABLE owner (id INTEGER PRIMARY KEY CHECK(id=1), proof BLOB NOT NULL) STRICT");
                        Query("CREATE TABLE runs (run TEXT PRIMARY KEY, destination TEXT NOT NULL UNIQUE, mode INTEGER NOT NULL," +
                              " epoch INTEGER NOT NULL, state INTEGER NOT NULL, seal BLOB NOT NULL, proof BLOB NOT NULL) STRICT");
                        Query("CREATE TABLE artifacts (run TEXT NOT NULL REFERENCES runs(run), name TEXT NOT NULL, producer INTEGER NOT NULL," +
                              " digest TEXT NOT NULL, payload BLOB NOT NULL, proof BLOB NOT NULL, PRIMARY KEY (run, name)) STRICT");
                        Query("CREATE TABLE selected (run TEXT NOT NULL, name TEXT NOT NULL, PRIMARY KEY (run, name)," +
                              " FOREIGN KEY (run, name) REFERENCES artifacts(run, name)) STRICT");
                        Change("INSERT INTO owner VALUES(1,?1)", proof);
                    }
                    Same(proof, (byte[])Query("SELECT proof FROM owner WHERE id=1").Single()[0]);
                    return true;
                });
            } catch { Close(); throw; }
        }
        void Close() {
            if (db != IntPtr.Zero) Sql.sqlite3_close_v2(db);
            db = IntPtr.Zero;
            if (key != null) CryptographicOperations.ZeroMemory(key);
        }
        public void Dispose() {
            lock (sync) {
                if (active) throw new InvalidOperationException();
                Close();
                GC.SuppressFinalize(this);
            }
        }
        ~Vault() { Close(); }
        public static Vault Create(string path, byte[] secret) => new Vault(path, secret, true);
        public static Vault Open(string path, byte[] secret) => new Vault(path, secret, false);
        public Attempt Reserve(string run, string destination, Mode mode, uint epoch) {
            Rights.Name(run); Rights.Name(destination);
            if (!Enum.IsDefined(mode)) throw new ArgumentException();
            var a = new Attempt(run, destination, mode, epoch);
            return Transaction(true, () => {
                var tag = StateTag(a, Phase.Open, Array.Empty<byte>());
                Change("INSERT INTO runs VALUES(?1,?2,?3,?4,0,x'',?5)", run, destination, (byte)mode, epoch, tag);
                return a;
            });
        }
        Attempt Lookup(string id, out Phase phase, out byte[] seal) {
            Rights.Name(id);
            var row = Query("SELECT destination, mode, epoch, state, seal, proof FROM runs WHERE run=?1", id).Single();
            var a = new Attempt(id, (string)row[0], (Mode)checked((byte)(long)row[1]), checked((uint)(long)row[2]));
            Rights.Name(a.Destination);
            phase = (Phase)checked((byte)(long)row[3]);
            seal = (byte[])row[4];
            Require(Enum.IsDefined(a.Mode) && Enum.IsDefined(phase));
            Same(StateTag(a, phase, seal), (byte[])row[5]);
            return a;
        }
        public Attempt Resume(string id) => Transaction(false, () => Lookup(id, out _, out _));
        Phase State(Attempt run, out byte[] seal) {
            Require(Lookup(run.Id, out var phase, out seal) == run);
            return phase;
        }
        public Phase Status(Attempt run) => Transaction(false, () => State(run, out _));
        void Transition(Attempt run, Phase next, byte[] seal) =>
            Change("UPDATE runs SET state=?2,seal=?3,proof=?4 WHERE run=?1", run.Id, (byte)next, seal, StateTag(run, next, seal));
        public void Cancel(Attempt run) {
            Transaction(true, () => {
                var state = State(run, out var seal);
                if (state == Phase.Open || state == Phase.Prepared) Transition(run, Phase.Cancelled, seal);
                else if (state == Phase.Installed) Transition(run, Phase.Withdrawn, seal);
                return true;
            });
        }
        public Workspace Grant(Attempt run, Role role, Pin[] read, string[] write) => new Workspace(this, run, role, read, write);
        internal Pin Put(Attempt run, string name, Role actor, byte[] bytes) {
            if (Rights.Writer(name, run.Mode) != actor) throw new UnauthorizedAccessException();
            var raw = (byte[])bytes.Clone();
            var item = Pin.Of(name, raw);
            return Transaction(true, () => {
                Require(State(run, out _) == Phase.Open);
                // Charge and terminal interlocks share one write transaction.
                // A stale workspace must not restart generation after scoring.
                if (name.StartsWith("attempt.jobs.", StringComparison.Ordinal)) {
                    foreach (var guard in new[]{"stop","job.scoring","job.builder.selection","job.unresolved"})
                        Require(Fetch(run, guard, true) == null);
                }
                Change("INSERT INTO artifacts VALUES(?1,?2,?3,?4,?5,?6)",
                    run.Id, name, (byte)actor, item.Sha256, raw, Origin(run, actor, item));
                return item;
            });
        }
        ObjectCopy Fetch(Attempt run, string name, bool optional = false) {
            var actor = Rights.Writer(name, run.Mode);
            var rows = Query("SELECT producer,digest,payload,proof FROM artifacts WHERE run=?1 AND name=?2", run.Id, name);
            if (optional && rows.Count == 0) return null;
            var row = rows.Single();
            var bytes = (byte[])row[2];
            var pin = Pin.Of(name, bytes);
            Require((long)row[0] == (long)actor && (string)row[1] == pin.Sha256);
            Same(Origin(run, actor, pin), (byte[])row[3]);
            return new ObjectCopy(pin, actor, bytes);
        }
        public Pin Binding(Attempt run, string name) => Transaction(false, () => {
            State(run, out _);
            return Fetch(run, name).Pin;
        });
        public Pin Optional(Attempt run, string name) => Transaction(false, () => {
            State(run, out _);
            return Fetch(run, name, true)?.Pin;
        });
        Snapshot Collect(Attempt run, Pin[] refs) {
            var result = new Snapshot();
            foreach (var pin in refs) {
                var item = Fetch(run, pin.Name);
                Require(item.Pin == pin);
                result.Add(item);
            }
            return result;
        }
        public Snapshot Copy(Attempt run, Pin[] refs) => Transaction(false, () => {
            State(run, out _);
            return Collect(run, refs);
        });

        static Ticket Select(Attempt run, Snapshot objects) {
            if (run.Mode == Mode.Example) throw new UnauthorizedAccessException();
            foreach (var name in Required) Require(objects.Get(name).Pin.Bytes != 0);
            if (run.Mode == Mode.Trial) Require(objects.Get("trial").Pin.Bytes != 0);
            using var hash = IncrementalHash.CreateHash(HashAlgorithmName.SHA256);
            hash.AppendData(Ascii("trame.selection/1"));
            foreach (var item in objects.All) {
                var pin = item.Pin;
                hash.AppendData(Octet((byte)pin.Name.Length));
                hash.AppendData(Ascii(pin.Name));
                hash.AppendData(Octet((byte)item.Role));
                hash.AppendData(BitConverter.GetBytes(pin.Bytes));
                hash.AppendData(Ascii(pin.Sha256));
            }
            return new Ticket(run, objects.Get("manifest").Pin, Convert.ToHexString(hash.GetHashAndReset()).ToLowerInvariant());
        }
        Installation Inspect(Attempt run, byte[] seal) {
            var snapshot = new Snapshot();
            foreach (var row in Query("SELECT name FROM selected WHERE run=?1 ORDER BY name", run.Id))
                snapshot.Add(Fetch(run, (string)row[0]));
            var ticket = Select(run, snapshot);
            Same(seal, Convert.FromHexString(ticket.Seal));
            return new Installation(ticket, snapshot);
        }
        public Ticket Prepare(Attempt run, Pin[] identities) => Transaction(true, () => {
            Require(State(run, out _) == Phase.Open);
            var view = Collect(run, identities);
            var ticket = Select(run, view);
            foreach (var item in view.All) Change("INSERT INTO selected VALUES(?1,?2)", run.Id, item.Pin.Name);
            Transition(run, Phase.Prepared, Convert.FromHexString(ticket.Seal));
            return ticket;
        });
        public Ticket Prepared(Attempt run) => Transaction(false, () => {
            var state = State(run, out var seal);
            Require(state == Phase.Prepared || state == Phase.Installed);
            return Inspect(run, seal).Ticket;
        });
        public Installation Recover(Ticket ticket) => Transaction(false, () => {
            var state = State(ticket.Run, out var seal);
            Require(state == Phase.Prepared || state == Phase.Installed);
            var view = Inspect(ticket.Run, seal);
            Require(view.Ticket == ticket);
            return state == Phase.Installed ? view : null;
        });
        // The publication supervisor alone owns the broker and supplies the
        // live gate. An exception or a negative decision rolls back the write.
        public void Commit(Ticket expected, uint currentEpoch, Func<Installation,bool> gate) {
            Transaction(true, () => {
                var run = expected.Run;
                Require(State(run, out var seal) == Phase.Prepared && currentEpoch == run.Epoch);
                var view = Inspect(run, seal);
                Require(view.Ticket == expected);
                if (gate == null || !gate(view)) throw new UnauthorizedAccessException();
                Transition(run, Phase.Installed, seal);
                return true;
            });
        }
        public Installation Installed(string destination) => Transaction(false, () => {
            Rights.Name(destination);
            var row = Query("SELECT run FROM runs WHERE destination=?1", destination).SingleOrDefault();
            if (row == null) return null;
            var run = Lookup((string)row[0], out var phase, out var seal);
            Require(run.Destination == destination);
            return phase == Phase.Installed ? Inspect(run, seal) : null;
        });
    }
}

// Trusted-service adapter for an installed OpenSSL 3 library. Only the
// host chooses the path and file digest. There is deliberately no key
// generation or signing interface. Its lifetime is the host process.
namespace Trame.Storage
{
    internal sealed class PinnedModule
    {
        [DllImport("kernel32.dll", CharSet=CharSet.Unicode, ExactSpelling=true, SetLastError=true)]
        static extern IntPtr LoadLibraryExW(string path, IntPtr reserved, uint flags);
        [DllImport("kernel32.dll", CharSet=CharSet.Unicode, ExactSpelling=true)]
        static extern uint GetModuleFileNameW(IntPtr image, StringBuilder name, uint size);

        readonly IntPtr image;
        internal readonly string identity;
        internal readonly string path;
        internal T Symbol<T>(string name) where T : Delegate =>
            Marshal.GetDelegateForFunctionPointer<T>(NativeLibrary.GetExport(image, name));
        internal PinnedModule(string absolute, string pin) {
            if (!OperatingSystem.IsWindows() || IntPtr.Size != 8 || !Path.IsPathFullyQualified(absolute))
                throw new PlatformNotSupportedException();
            path = Path.GetFullPath(absolute);
            for (string p = path; p != null; p = Path.GetDirectoryName(p))
                if ((File.GetAttributes(p) & FileAttributes.ReparsePoint) != 0) throw new UnauthorizedAccessException();
            using var file = new FileStream(path, FileMode.Open, FileAccess.Read, FileShare.Read);
            identity = Convert.ToHexString(SHA256.HashData(file)).ToLowerInvariant();
            if (identity != pin) throw new InvalidDataException("Verifier identity");
            image = LoadLibraryExW(path, IntPtr.Zero, 0x800); // system directory for dependencies
            if (image == IntPtr.Zero) throw new DllNotFoundException("Installed verifier unavailable");
            var name = new StringBuilder(32768);
            uint length = GetModuleFileNameW(image, name, (uint)name.Capacity);
            if (length == 0 || length >= name.Capacity || !String.Equals(path, name.ToString(), StringComparison.OrdinalIgnoreCase))
                throw new InvalidDataException("Unexpected verifier mapping");
        }
    }

    public sealed class DetachedVerifier
    {
        delegate IntPtr Allocate();
        delegate void Release(IntPtr handle);
        delegate int Configure(ulong flags, IntPtr settings);
        delegate IntPtr ReadKey(IntPtr library, byte[] algorithm, IntPtr options, byte[] key, nuint count);
        delegate int Begin(IntPtr context, IntPtr pctx, IntPtr digest, IntPtr library, IntPtr options, IntPtr key, IntPtr parameters);
        delegate int Finish(IntPtr context, byte[] signature, nuint signatureSize, byte[] body, nuint size);
        readonly PinnedModule library;
        static readonly object sync = new object();
        static DetachedVerifier instance;
        T Symbol<T>(string name) where T : Delegate => library.Symbol<T>(name);

        DetachedVerifier(string absolute, string pin) {
            library = new PinnedModule(absolute, pin);
            // OPENSSL_INIT_NO_LOAD_CONFIG. No configuration or provider
            // selection is read from model data or sent by a package.
            if (Symbol<Configure>("OPENSSL_init_crypto")(0x80, IntPtr.Zero) != 1)
                throw new InvalidOperationException("Verifier initialization");
        }
        public static DetachedVerifier Install(string absolute, string pin) {
            lock (sync) {
                if (instance == null) instance = new DetachedVerifier(absolute, pin);
                if (instance.library.identity != pin || instance.library.path != Path.GetFullPath(absolute))
                    throw new InvalidOperationException("Verifier already bound");
                return instance;
            }
        }
        public bool Verify(byte[] key, byte[] message, byte[] signature) {
            if (key.Length != 32 || signature.Length != 64 || message.Length > 4194304 || key.All(b => b == 0)) return false;
            var nil = IntPtr.Zero;
            var lib = Symbol<Allocate>("OSSL_LIB_CTX_new")();
            if (lib == nil) throw new InvalidOperationException("Missing verification context");
            try {
                var pk = Symbol<ReadKey>("EVP_PKEY_new_raw_public_key_ex")(lib, Sql.Text("ED25519"), nil, key, 32);
                if (pk == nil) throw new InvalidOperationException("Key import failed");
                try {
                    var ctx = Symbol<Allocate>("EVP_MD_CTX_new")();
                    if (ctx == nil) throw new InvalidOperationException("Signature context");
                    try {
                        if (Symbol<Begin>("EVP_DigestVerifyInit_ex")(ctx, nil, nil, lib, nil, pk, nil) != 1)
                            throw new InvalidOperationException("Signature verifier");
                        int result = Symbol<Finish>("EVP_DigestVerify")(ctx, signature, 64, message, (nuint)message.Length);
                        if (result < 0) throw new InvalidOperationException("Verification error");
                        return result == 1;
                    } finally { Symbol<Release>("EVP_MD_CTX_free")(ctx); }
                } finally { Symbol<Release>("EVP_PKEY_free")(pk); }
            } finally { Symbol<Release>("OSSL_LIB_CTX_free")(lib); }
        }
    }
}

namespace Trame.Storage
{
    // Match bootstrap/recovery/approval_bridge.h. Trusted application
    // state is borrowed under a read lease for this single call only.
    public sealed class ApprovalVerifier
    {
        [StructLayout(LayoutKind.Sequential, Pack=8)]
        struct View { public IntPtr address; public ulong length; }
        [StructLayout(LayoutKind.Sequential, Pack=8)]
        struct State {
            public uint size, domain;
            public View authorities, configuration, head, subject;
        }
        [StructLayout(LayoutKind.Sequential, Pack=8)]
        struct Request {
            public uint size, domain;
            public View directory, pins, approvals, trial;
            public uint hasTrial, reserved;
        }
        [StructLayout(LayoutKind.Sequential, Pack=8)]
        struct Callbacks {
            public uint size, version;
            public IntPtr context, current, verify;
        }
        [UnmanagedFunctionPointer(CallingConvention.Cdecl)]
        delegate uint Version();
        [UnmanagedFunctionPointer(CallingConvention.Cdecl)]
        delegate int Check(ref Request request, ref Callbacks callbacks, IntPtr diagnostics, ulong capacity, out ulong written);
        [UnmanagedFunctionPointer(CallingConvention.Cdecl)]
        delegate int Current(IntPtr context, out State state);
        [UnmanagedFunctionPointer(CallingConvention.Cdecl)]
        delegate int VerifyBytes(IntPtr context, IntPtr key, IntPtr message, ulong size, IntPtr signature);

        sealed class Inputs : IDisposable {
            readonly List<GCHandle> handles = new List<GCHandle>(8);
            View Keep(byte[] data, ulong count) {
                var h = GCHandle.Alloc(data, GCHandleType.Pinned);
                handles.Add(h);
                return new View { address=h.AddrOfPinnedObject(), length=count };
            }
            public View Copy(byte[] bytes) {
                if (bytes == null || bytes.Length == 0 || bytes.Length > 4194304) throw new InvalidDataException();
                return Keep((byte[])bytes.Clone(), (ulong)bytes.Length);
            }
            public View PathView(string file) {
                if (!Path.IsPathFullyQualified(file) || file.Length > 32767 || file.IndexOf('\0') >= 0)
                    throw new InvalidDataException();
                return Keep(new UnicodeEncoding(false,false,true).GetBytes(file), (ulong)file.Length);
            }
            public void Dispose() {
                foreach (var h in handles) h.Free();
                handles.Clear();
            }
        }
        readonly PinnedModule library;
        readonly Check check;
        static ApprovalVerifier instance;
        static readonly object sync = new object();
        ApprovalVerifier(string file, string sha256) {
            library = new PinnedModule(file,sha256);
            if (Marshal.SizeOf<State>() != 72 || Marshal.SizeOf<Request>() != 80 || Marshal.SizeOf<Callbacks>() != 32 ||
                library.Symbol<Version>("trame_approval_abi_v1")() != 1)
                throw new InvalidDataException("Approval ABI");
            check = library.Symbol<Check>("trame_approval_check_v1");
        }
        public static ApprovalVerifier Install(string file, string sha256) {
            lock (sync) {
                if (instance == null) instance = new ApprovalVerifier(file,sha256);
                if (instance.library.identity != sha256 || instance.library.path != Path.GetFullPath(file))
                    throw new InvalidOperationException("Approval verifier already bound");
                return instance;
            }
        }
        static byte[] Read(IntPtr source, int length) {
            if (source == IntPtr.Zero || length < 1 || length > 4194304) throw new InvalidDataException();
            var data = new byte[length];
            Marshal.Copy(source,data,0,length);
            return data;
        }
        public int Confirm(string directory, string pins, string domain, byte[] authorities, byte[] configuration,
            byte[] head, byte[] subject, byte[] approvals, byte[] trial, DetachedVerifier verifier) {
            uint code = domain switch { "development" => 0u, "operational" => 1u, _ => throw new InvalidDataException() };
            using var memory = new Inputs();
            var state = new State { size=72, domain=code, authorities=memory.Copy(authorities),
                configuration=memory.Copy(configuration), head=memory.Copy(head), subject=memory.Copy(subject) };
            var request = new Request { size=80, domain=code, directory=memory.PathView(directory),
                pins=memory.PathView(pins), approvals=memory.Copy(approvals) };
            if (trial != null) { request.trial = memory.Copy(trial); request.hasTrial = 1; }
            int confirmations = 0, verifications = 0;
            Current current = (IntPtr context, out State destination) => {
                destination = state;
                ++confirmations;
                return 0;
            };
            VerifyBytes verify = (context,key,body,count,signature) => {
                try {
                    if (verifier == null) return 5;
                    if (count == 0 || count > 4194304) return 4;
                    if (!verifier.Verify(Read(key,32),Read(body,(int)count),Read(signature,64))) return 4;
                    ++verifications;
                    return 0;
                } catch { return 6; }
            };
            var callbacks = new Callbacks { size=32, version=1, current=Marshal.GetFunctionPointerForDelegate(current),
                verify=Marshal.GetFunctionPointerForDelegate(verify) };
            try {
                int status = check(ref request,ref callbacks,IntPtr.Zero,0,out _);
                if (status == 0 && (confirmations < 2 || verifications < (trial == null ? 6 : 7)))
                    throw new InvalidDataException("Incomplete verification callbacks");
                return status;
            } finally { GC.KeepAlive(current); GC.KeepAlive(verify); }
        }
    }
}
