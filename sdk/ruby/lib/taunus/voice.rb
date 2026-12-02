# frozen_string_literal: true

# Generated from session/voice/api.toml by tools/apigen. Do not edit; change the api.toml and regenerate.
require_relative "runtime"

module Taunus
module Voice
  # What the assistant is doing.
  class VoiceEvent
    # listening, transcribing, thinking, answering, done or idle.
    attr_accessor :voice

    def initialize(voice: "")
      @voice = voice
    end

    def self.from_h(h)
      new(
        voice: h["voice"].nil? ? "" : h["voice"]
      )
    end

    def to_h
      {
        "voice" => @voice
      }
    end
  end

  # The question as the assistant understood it.
  class HeardEvent
    attr_accessor :heard

    def initialize(heard: "")
      @heard = heard
    end

    def self.from_h(h)
      new(
        heard: h["heard"].nil? ? "" : h["heard"]
      )
    end

    def to_h
      {
        "heard" => @heard
      }
    end
  end

  # The answer so far, plain text.
  class AnswerEvent
    attr_accessor :answer

    def initialize(answer: "")
      @answer = answer
    end

    def self.from_h(h)
      new(
        answer: h["answer"].nil? ? "" : h["answer"]
      )
    end

    def to_h
      {
        "answer" => @answer
      }
    end
  end

  class ErrorEvent
    attr_accessor :error

    def initialize(error: "")
      @error = error
    end

    def self.from_h(h)
      new(
        error: h["error"].nil? ? "" : h["error"]
      )
    end

    def to_h
      {
        "error" => @error
      }
    end
  end

  # The voice assistant: what it is doing, what it heard and its answer. Every client gets every event.
  class Client < Taunus::Client
    def initialize
      super("taunus-voice.sock")
    end

    # What the assistant is doing.
    def on_voice(&block)
      on(:voice, &block)
    end

    # The question as the assistant understood it.
    def on_heard(&block)
      on(:heard, &block)
    end

    # The answer so far, plain text.
    def on_answer(&block)
      on(:answer, &block)
    end

    def on_error(&block)
      on(:error, &block)
    end

    private

    def handle(message)
      return emit(:voice, VoiceEvent.from_h(message)) if message.key?("voice")
      return emit(:heard, HeardEvent.from_h(message)) if message.key?("heard")
      return emit(:answer, AnswerEvent.from_h(message)) if message.key?("answer")
      return emit(:error, ErrorEvent.from_h(message)) if message.key?("error")
    end

    public

    # Chat: its language model is loading (the assistant keeps its own out of memory).
    def llm_loading
      send_json({ "llm" => "loading" })
    end

    # Chat: its language model is in memory; it stays until this connection closes.
    def llm_ready
      send_json({ "llm" => "ready" })
    end

    # Drop the question in progress (the shell: panel dismissed, or the device locked).
    def cancel
      send_json({ "cancel" => true })
    end

    # For tests: this audio (16 kHz, signed 16 bit, mono, raw) goes into the pipeline in place of the microphones.
    def feed(path)
      send_json({ "feed" => path })
    end
  end
end
end
