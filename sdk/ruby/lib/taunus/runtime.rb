# The part every generated client shares. Copied into the SDK by tools/apigen.
require "json"
require "socket"
require "timeout"

module Taunus
  # The service answered a request with an error.
  class ApiError < StandardError; end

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
      @pending = {}
      @next_rid = 0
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

    # Sends a request with a "rid" and waits for the reply that carries it (a Hash). Raises ApiError when the
    # service answers with an error, Timeout::Error when it does not answer.
    def request(hash, timeout)
      queue = Queue.new
      rid = @write_lock.synchronize { @pending[@next_rid += 1] = queue; @next_rid }
      begin
        send_json(hash.merge("rid" => rid))
        reply = queue.pop(timeout: timeout)
        raise Timeout::Error, "the service did not answer" if reply.nil?
        raise reply if reply.is_a?(Exception)
        raise ApiError, reply["error"] if reply["error"].is_a?(String)

        reply
      ensure
        @write_lock.synchronize { @pending.delete(rid) }
      end
    end

    # Hands a reply ({"reply": rid, ...}) to the request waiting for it; false: not a reply.
    def complete_reply(message)
      rid = message["reply"]
      return false unless rid.is_a?(Integer)

      queue = @write_lock.synchronize { @pending[rid] }
      queue&.push(message)
      true
    end

    def read_loop
      error = nil
      @socket.each_line do |line|
        line = line.strip
        next if line.empty?

        message = JSON.parse(line)
        handle(message) unless complete_reply(message)
      end
    rescue IOError, SystemCallError, JSON::ParserError => e
      error = e unless @closed
    ensure
      failure = error || IOError.new("the service closed the connection")
      @write_lock.synchronize { @pending.values.each { |q| q.push(failure) } }
      @on_disconnect&.call(error) unless @closed
    end
  end

  # A service that takes one line of text per connection.
  module Command
    # An argument for a command line: a line break would start another command.
    def self.arg(value)
      value = value.to_s
      raise ArgumentError, "a command argument cannot contain a line break" if value.match?(/[\r\n]/)

      value
    end

    # Sends the line and returns the answer (the service closes the connection after it).
    def self.send_line(socket_name, line, timeout)
      UNIXSocket.open(Client.socket_path(socket_name)) do |socket|
        socket.write("#{line}\n")
        socket.close_write
        return Timeout.timeout(timeout) { socket.read.to_s.strip }
      end
    end
  end
end
