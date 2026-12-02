# The part every generated client shares. Copied into the SDK by tools/apigen.
require "json"
require "socket"

module Taunus
  # A connection to a Taunus service: JSON lines on a Unix socket in the runtime directory.
  class Client
    # Where the service's socket lives: $XDG_RUNTIME_DIR/<name>.
    def self.socket_path(name)
      File.join(ENV.fetch("XDG_RUNTIME_DIR", "/tmp"), name)
    end

    # Connects at once; raises Errno::ENOENT or Errno::ECONNREFUSED when the service is not running.
    def initialize(socket_name)
      @socket = UNIXSocket.new(self.class.socket_path(socket_name))
      @write_lock = Mutex.new
      @handlers = Hash.new { |h, k| h[k] = [] }
      @closed = false
    end

    # Starts delivering events (on a reader thread). Call once, after registering the handlers.
    def start
      @reader = Thread.new { read_loop }
      self
    end

    # Called on the reader thread when the service closes the connection or it breaks (the error, or nil).
    def on_disconnect(&block)
      @on_disconnect = block
      self
    end

    def close
      @closed = true
      @socket.close unless @socket.closed?
    end

    private

    def on(event, &block)
      @handlers[event] << block
      self
    end

    def emit(event, value)
      @handlers[event].each { |h| h.call(value) }
    end

    # Sends one request: a Hash that becomes a JSON object, a newline ends it.
    def send_json(hash)
      @write_lock.synchronize { @socket.write("#{JSON.generate(hash)}\n") }
    end

    # One message from the service, parsed (a Hash). The generated client overrides this.
    def handle(_message); end

    def read_loop
      error = nil
      @socket.each_line do |line|
        line = line.strip
        handle(JSON.parse(line)) unless line.empty?
      end
    rescue IOError, SystemCallError, JSON::ParserError => e
      error = e unless @closed
    ensure
      @on_disconnect&.call(error) unless @closed
    end
  end
end
