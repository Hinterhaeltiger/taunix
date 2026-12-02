# frozen_string_literal: true

# Generated from session/shell/api.toml by tools/apigen. Do not edit; change the api.toml and regenerate.
require_relative "runtime"

module Taunus
module Shell
  # Ask the shell to open an app or a settings page, go home, show the recent apps or go back.
  class Client
    # Whether the shell is running.
    def ping
      Taunus::Command.send_line("taunus-shell.sock", "ping", 5)
    end

    # Open (or raise) an app by its app ID.
    def open_app(app_id)
      Taunus::Command.send_line("taunus-shell.sock", "open #{Taunus::Command.arg(app_id)}", 5)
      nil
    end

    # Open Settings on a page, for example wifi.
    def open_settings(page)
      Taunus::Command.send_line("taunus-shell.sock", "settings #{Taunus::Command.arg(page)}", 5)
      nil
    end

    def go_home
      Taunus::Command.send_line("taunus-shell.sock", "home", 5)
      nil
    end

    def show_recents
      Taunus::Command.send_line("taunus-shell.sock", "recents", 5)
      nil
    end

    # Back with nothing left to go back to inside the app: the app that opened this one, or home.
    def go_back
      Taunus::Command.send_line("taunus-shell.sock", "back", 5)
      nil
    end
  end
end
end
