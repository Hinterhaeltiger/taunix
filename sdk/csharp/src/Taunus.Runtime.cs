// The part every generated client shares. Copied into the SDK by tools/apigen.
#nullable enable
using System;
using System.IO;
using System.Net.Sockets;
using System.Text;
using System.Text.Json;
using System.Threading;

namespace Taunus;

/// <summary>A connection to a Taunus service: JSON lines on a Unix socket in the runtime directory.</summary>
public abstract class TaunusClient : IDisposable
{
    private readonly Socket _socket;
    private readonly Stream _stream;
    private readonly object _writeLock = new();
    private readonly Thread _reader;
    private bool _disposed;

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
        if (!_disposed) Disconnected?.Invoke(error);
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
