# frozen_string_literal: true

# Generated from session/shell/auth.api.toml by tools/apigen. Do not edit; change the api.toml and regenerate.
require_relative "runtime"

module Taunus
module Auth
  # Proof that the person at the device knows the passcode.
  class Client
    # Show the passcode screen; waits for the user (up to two minutes). Returns the signed token, "denied" or an error word. The nonce is 16 to 64 random bytes in lower case hex; the purpose names what the proof is for.
    def request_proof(purpose, nonce_hex)
      Taunus::Command.send_line("taunus-auth.sock", "#{Taunus::Command.arg(purpose)} #{Taunus::Command.arg(nonce_hex)}", 125)
    end
  end
end
end
