// The part every generated client shares. Copied into the SDK by tools/apigen.
#nullable enable
using System;
using System.Collections.Concurrent;
using System.IO;
using System.Net.Sockets;
using System.Text;
using System.Text.Json;
using System.Threading;
using System.Threading.Tasks;

namespace Taunus;

/// <summary>The service answered a request with an error.</summary>
public sealed class ApiException : Exception
{
    public ApiException(string message) : base(message) { }
}

/// <summary>A connection to a Taunus service: JSON lines on a Unix socket in the runtime directory.</summary>
public abstract class TaunusClient : IDisposable
{
    private readonly Socket _socket;
    private readonly Stream _stream;
    private readonly object _writeLock = new();
    private readonly Thread _reader;
    private bool _disposed;
    private long _nextRid;
    private readonly ConcurrentDictionary<long, TaskCompletionSource<string>> _pending = new();

    /// <summary>Raised on the reading thread when the service closes the connection or it breaks.</summary>
    public event Action<Exception?>? Disconnected;

    /// <summary>Where the service's socket lives: <c>$XDG_RUNTIME_DIR/&lt;name&gt;</c>.</summary>
    public static string SocketPath(string name) =>
        Path.Combine(Environment.GetEnvironmentVariable("XDG_RUNTIME_DIR") ?? "/tmp", name);

    /// <summary>Connects at once; throws <see cref="SocketException"/> when the service is not running.</summary>
    protected TaunusClient(string socketName)
    {
        _socket = new Socket(AddressFamily.Unix, SocketType.Stream, ProtocolType.Unspecified);
        _socket.Connect(new UnixDomainSocketEndPoint(SocketPath(socketName)));
        _stream = new NetworkStream(_socket, ownsSocket: false);
        _reader = new Thread(ReadLoop) { IsBackground = true, Name = "taunus-" + socketName };
    }

    /// <summary>Starts delivering events. Call once, after subscribing to them.</summary>
    public void Start() => _reader.Start();

    /// <summary>One line from the service (JSON). Called on the reading thread.</summary>
    protected abstract void OnLine(string line);

    private void ReadLoop()
    {
        Exception? error = null;
        try
        {
            using var reader = new StreamReader(_stream, new UTF8Encoding(false));
            while (reader.ReadLine() is { } line)
            {
                if (line.Length > 0) OnLine(line);
            }
        }
        catch (Exception e) when (!_disposed)
        {
            error = e;
        }
        foreach (var p in _pending.Values) p.TrySetException(error ?? new IOException("the service closed the connection"));
        if (!_disposed) Disconnected?.Invoke(error);
    }

    /// <summary>Sends a request with a <c>rid</c> and waits for the reply that carries it (its raw JSON line).</summary>
    protected async Task<string> Request(Action<Utf8JsonWriter, long> write, TimeSpan? timeout)
    {
        var rid = Interlocked.Increment(ref _nextRid);
        var done = new TaskCompletionSource<string>(TaskCreationOptions.RunContinuationsAsynchronously);
        _pending[rid] = done;
        try
        {
            Send(w => write(w, rid));
            using var cts = new CancellationTokenSource(timeout ?? TimeSpan.FromSeconds(10));
            using var _ = cts.Token.Register(() => done.TrySetException(new TimeoutException("the service did not answer")));
            return await done.Task.ConfigureAwait(false);
        }
        finally
        {
            _pending.TryRemove(rid, out var _);
        }
    }

    /// <summary>Hands a reply (<c>{"reply": rid, ...}</c>) to the request waiting for it; false: not a reply.</summary>
    protected bool CompleteReply(JsonElement root, string line)
    {
        if (!root.TryGetProperty("reply", out var rid) || rid.ValueKind != JsonValueKind.Number) return false;
        if (_pending.TryGetValue(rid.GetInt64(), out var done))
        {
            if (root.TryGetProperty("error", out var e) && e.ValueKind == JsonValueKind.String) done.TrySetException(new ApiException(e.GetString()!));
            else done.TrySetResult(line);
        }
        return true;
    }

    /// <summary>Sends one request: the writer produces a JSON object, a newline ends it.</summary>
    protected void Send(Action<Utf8JsonWriter> write)
    {
        using var buffer = new MemoryStream();
        using (var w = new Utf8JsonWriter(buffer)) write(w);
        buffer.WriteByte((byte)'\n');
        lock (_writeLock) _stream.Write(buffer.GetBuffer(), 0, (int)buffer.Length);
    }

    public void Dispose()
    {
        _disposed = true;
        _socket.Dispose();
    }
}

/// <summary>A service that takes one line of text per connection.</summary>
public static class TaunusCommand
{
    /// <summary>An argument for a command line: a line break would start another command.</summary>
    public static string Arg(string value)
    {
        if (value.AsSpan().IndexOfAny('\n', '\r') >= 0) throw new ArgumentException("a command argument cannot contain a line break");
        return value;
    }

    /// <summary>Sends the line and returns the answer (the service closes the connection after it).</summary>
    public static string Send(string socketName, string line, TimeSpan timeout)
    {
        using var socket = new Socket(AddressFamily.Unix, SocketType.Stream, ProtocolType.Unspecified);
        socket.ReceiveTimeout = socket.SendTimeout = (int)timeout.TotalMilliseconds;
        socket.Connect(new UnixDomainSocketEndPoint(TaunusClient.SocketPath(socketName)));
        socket.Send(new UTF8Encoding(false).GetBytes(line + "\n"));
        socket.Shutdown(SocketShutdown.Send);
        // read to the end by hand: after Shutdown a NetworkStream refuses to be made on the socket
        using var answer = new MemoryStream();
        var buffer = new byte[1024];
        int n;
        while ((n = socket.Receive(buffer)) > 0) answer.Write(buffer, 0, n);
        return new UTF8Encoding(false).GetString(answer.GetBuffer(), 0, (int)answer.Length).Trim();
    }
}
