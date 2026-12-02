# frozen_string_literal: true

# Generated from session/accounts/api.toml by tools/apigen. Do not edit; change the api.toml and regenerate.
require_relative "runtime"

module Taunus
module Accountsd
  # A calendar of an account.
  class Cal
    # CalDAV collection URL, Graph calendar id or the .ics URL.
    attr_accessor :id
    attr_accessor :name
    attr_accessor :color
    attr_accessor :on

    def initialize(id: "", name: "", color: "", on: false)
      @id = id
      @name = name
      @color = color
      @on = on
    end

    def self.from_h(h)
      new(
        id: h["id"].nil? ? "" : h["id"],
        name: h["name"].nil? ? "" : h["name"],
        color: h["color"].nil? ? "" : h["color"],
        on: h["on"].nil? ? false : h["on"]
      )
    end

    def to_h
      {
        "id" => @id,
        "name" => @name,
        "color" => @color,
        "on" => @on
      }
    end
  end

  # An account as clients see it (without its secret).
  class Account
    attr_accessor :id
    # icloud, google, microsoft, caldav, ics, homeassistant or claude.
    attr_accessor :kind
    # What the user sees: the e-mail address, the server name, "Home".
    attr_accessor :name
    attr_accessor :url
    attr_accessor :user
    # Claude: the model. The daemon leaves it out while it is empty.
    attr_accessor :model
    attr_accessor :expires_ms
    attr_accessor :calendars
    # Empty: fine; else the last error in plain words.
    attr_accessor :status
    attr_accessor :synced_ms
    attr_accessor :has_secret
    # calendar, home or assistant.
    attr_accessor :services

    def initialize(id: 0, kind: "", name: "", url: "", user: "", model: "", expires_ms: 0, calendars: [], status: "", synced_ms: 0, has_secret: false, services: [])
      @id = id
      @kind = kind
      @name = name
      @url = url
      @user = user
      @model = model
      @expires_ms = expires_ms
      @calendars = calendars
      @status = status
      @synced_ms = synced_ms
      @has_secret = has_secret
      @services = services
    end

    def self.from_h(h)
      new(
        id: h["id"].nil? ? 0 : h["id"],
        kind: h["kind"].nil? ? "" : h["kind"],
        name: h["name"].nil? ? "" : h["name"],
        url: h["url"].nil? ? "" : h["url"],
        user: h["user"].nil? ? "" : h["user"],
        model: h["model"].nil? ? "" : h["model"],
        expires_ms: h["expires_ms"].nil? ? 0 : h["expires_ms"],
        calendars: h["calendars"].nil? ? [] : h["calendars"].map { |x| Cal.from_h(x) },
        status: h["status"].nil? ? "" : h["status"],
        synced_ms: h["synced_ms"].nil? ? 0 : h["synced_ms"],
        has_secret: h["has_secret"].nil? ? false : h["has_secret"],
        services: h["services"].nil? ? [] : h["services"]
      )
    end

    def to_h
      {
        "id" => @id,
        "kind" => @kind,
        "name" => @name,
        "url" => @url,
        "user" => @user,
        "model" => @model,
        "expires_ms" => @expires_ms,
        "calendars" => @calendars.map { |x| x.to_h },
        "status" => @status,
        "synced_ms" => @synced_ms,
        "has_secret" => @has_secret,
        "services" => @services
      }
    end
  end

  # One occurrence of an event (recurring events are expanded).
  class CalendarEvent
    attr_accessor :account
    attr_accessor :cal
    attr_accessor :uid
    attr_accessor :title
    attr_accessor :location
    attr_accessor :start_ms
    attr_accessor :end_ms
    attr_accessor :all_day
    attr_accessor :color
    attr_accessor :cal_name

    def initialize(account: 0, cal: "", uid: "", title: "", location: "", start_ms: 0, end_ms: 0, all_day: false, color: "", cal_name: "")
      @account = account
      @cal = cal
      @uid = uid
      @title = title
      @location = location
      @start_ms = start_ms
      @end_ms = end_ms
      @all_day = all_day
      @color = color
      @cal_name = cal_name
    end

    def self.from_h(h)
      new(
        account: h["account"].nil? ? 0 : h["account"],
        cal: h["cal"].nil? ? "" : h["cal"],
        uid: h["uid"].nil? ? "" : h["uid"],
        title: h["title"].nil? ? "" : h["title"],
        location: h["location"].nil? ? "" : h["location"],
        start_ms: h["start_ms"].nil? ? 0 : h["start_ms"],
        end_ms: h["end_ms"].nil? ? 0 : h["end_ms"],
        all_day: h["all_day"].nil? ? false : h["all_day"],
        color: h["color"].nil? ? "" : h["color"],
        cal_name: h["cal_name"].nil? ? "" : h["cal_name"]
      )
    end

    def to_h
      {
        "account" => @account,
        "cal" => @cal,
        "uid" => @uid,
        "title" => @title,
        "location" => @location,
        "start_ms" => @start_ms,
        "end_ms" => @end_ms,
        "all_day" => @all_day,
        "color" => @color,
        "cal_name" => @cal_name
      }
    end
  end

  # A sign-in in progress (Microsoft: device code; Google: a page to show).
  class Login
    # microsoft or google.
    attr_accessor :kind
    # starting, code (Microsoft: show code and url), browser (Google: show url), finishing, done or error.
    attr_accessor :stage
    attr_accessor :url
    attr_accessor :code
    # Microsoft: when the code stops working (epoch ms).
    attr_accessor :until_
    attr_accessor :gen
    attr_accessor :error

    def initialize(kind: "", stage: "", url: nil, code: nil, until_: nil, gen: nil, error: nil)
      @kind = kind
      @stage = stage
      @url = url
      @code = code
      @until_ = until_
      @gen = gen
      @error = error
    end

    def self.from_h(h)
      new(
        kind: h["kind"].nil? ? "" : h["kind"],
        stage: h["stage"].nil? ? "" : h["stage"],
        url: (h["url"].nil? ? nil : h["url"]),
        code: (h["code"].nil? ? nil : h["code"]),
        until_: (h["until"].nil? ? nil : h["until"]),
        gen: (h["gen"].nil? ? nil : h["gen"]),
        error: (h["error"].nil? ? nil : h["error"])
      )
    end

    def to_h
      {
        "kind" => @kind,
        "stage" => @stage,
        "url" => (@url.nil? ? nil : @url),
        "code" => (@code.nil? ? nil : @code),
        "until" => (@until_.nil? ? nil : @until_),
        "gen" => (@gen.nil? ? nil : @gen),
        "error" => (@error.nil? ? nil : @error)
      }
    end
  end

  # What the user entered to add an account (which fields a kind needs: see the accounts crate docs).
  class NewAccount
    attr_accessor :kind
    attr_accessor :name
    attr_accessor :url
    attr_accessor :user
    # Password, token or API key.
    attr_accessor :secret
    # Claude: the model.
    attr_accessor :model

    def initialize(kind: "", name: "", url: "", user: "", secret: "", model: "")
      @kind = kind
      @name = name
      @url = url
      @user = user
      @secret = secret
      @model = model
    end

    def self.from_h(h)
      new(
        kind: h["kind"].nil? ? "" : h["kind"],
        name: h["name"].nil? ? "" : h["name"],
        url: h["url"].nil? ? "" : h["url"],
        user: h["user"].nil? ? "" : h["user"],
        secret: h["secret"].nil? ? "" : h["secret"],
        model: h["model"].nil? ? "" : h["model"]
      )
    end

    def to_h
      {
        "kind" => @kind,
        "name" => @name,
        "url" => @url,
        "user" => @user,
        "secret" => @secret,
        "model" => @model
      }
    end
  end

  # Show or hide one calendar.
  class CalendarSwitch
    attr_accessor :account
    attr_accessor :cal
    attr_accessor :on

    def initialize(account: 0, cal: "", on: false)
      @account = account
      @cal = cal
      @on = on
    end

    def self.from_h(h)
      new(
        account: h["account"].nil? ? 0 : h["account"],
        cal: h["cal"].nil? ? "" : h["cal"],
        on: h["on"].nil? ? false : h["on"]
      )
    end

    def to_h
      {
        "account" => @account,
        "cal" => @cal,
        "on" => @on
      }
    end
  end

  class TimeRange
    # Epoch ms.
    attr_accessor :from
    # Epoch ms.
    attr_accessor :to

    def initialize(from: 0, to: 0)
      @from = from
      @to = to
    end

    def self.from_h(h)
      new(
        from: h["from"].nil? ? 0 : h["from"],
        to: h["to"].nil? ? 0 : h["to"]
      )
    end

    def to_h
      {
        "from" => @from,
        "to" => @to
      }
    end
  end

  # The whole state, on connecting and after every change.
  class StateEvent
    attr_accessor :accounts
    attr_accessor :login
    attr_accessor :syncing
    # Microsoft sign-in is set up.
    attr_accessor :microsoft_ready

    def initialize(accounts: [], login: nil, syncing: false, microsoft_ready: false)
      @accounts = accounts
      @login = login
      @syncing = syncing
      @microsoft_ready = microsoft_ready
    end

    def self.from_h(h)
      new(
        accounts: h["accounts"].nil? ? [] : h["accounts"].map { |x| Account.from_h(x) },
        login: (h["login"].nil? ? nil : Login.from_h(h["login"])),
        syncing: h["syncing"].nil? ? false : h["syncing"],
        microsoft_ready: h["microsoft_ready"].nil? ? false : h["microsoft_ready"]
      )
    end

    def to_h
      {
        "accounts" => @accounts.map { |x| x.to_h },
        "login" => (@login.nil? ? nil : @login.to_h),
        "syncing" => @syncing,
        "microsoft_ready" => @microsoft_ready
      }
    end
  end

  # A sync or a change made the calendar events different: ask for them again.
  class EventsChangedEvent
    attr_accessor :events_changed

    def initialize(events_changed: false)
      @events_changed = events_changed
    end

    def self.from_h(h)
      new(
        events_changed: h["events_changed"].nil? ? false : h["events_changed"]
      )
    end

    def to_h
      {
        "events_changed" => @events_changed
      }
    end
  end

  class AddedReply
    # The new account's id.
    attr_accessor :added

    def initialize(added: 0)
      @added = added
    end

    def self.from_h(h)
      new(
        added: h["added"].nil? ? 0 : h["added"]
      )
    end

    def to_h
      {
        "added" => @added
      }
    end
  end

  class EventListReply
    attr_accessor :events

    def initialize(events: [])
      @events = events
    end

    def self.from_h(h)
      new(
        events: h["events"].nil? ? [] : h["events"].map { |x| CalendarEvent.from_h(x) }
      )
    end

    def to_h
      {
        "events" => @events.map { |x| x.to_h }
      }
    end
  end

  class AnswerReply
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

  # The online accounts (calendars, Home Assistant, the Claude assistant). A client gets the state on connecting and after every change.
  class Client < Taunus::Client
    def initialize
      super("taunus-accountsd.sock")
    end

    # The whole state, on connecting and after every change.
    def on_state(&block)
      on(:state, &block)
    end

    # A sync or a change made the calendar events different: ask for them again.
    def on_events_changed(&block)
      on(:events_changed, &block)
    end

    private

    def handle(message)
      return emit(:state, StateEvent.from_h(message)) if message.key?("accounts")
      return emit(:events_changed, EventsChangedEvent.from_h(message)) if message.key?("events_changed")
    end

    public

    # Check the sign-in, then add the account. Fails with an error in plain words.
    def add_account(account, timeout: 10)
      AddedReply.from_h(request({ "add" => account.to_h }, timeout))
    end

    def remove_account(id)
      send_json({ "remove" => id })
    end

    def set_calendar(calendar)
      send_json({ "calendar" => calendar.to_h })
    end

    # Sync the calendars now (they sync every 15 minutes anyway).
    def sync
      send_json({ "sync" => true })
    end

    # The cached events that overlap the range.
    def list_events(range, timeout: 10)
      EventListReply.from_h(request({ "events" => range.to_h }, timeout))
    end

    # Start the Microsoft sign-in; progress arrives in the state's login.
    def login_microsoft
      send_json({ "login" => "microsoft" })
    end

    # Start the Google sign-in; progress arrives in the state's login.
    def login_google
      send_json({ "login" => "google" })
    end

    def cancel_login
      send_json({ "login" => "cancel" })
    end

    # Ask the assistant; a follow-up within five minutes continues the conversation.
    def ask(question, timeout: 10)
      AnswerReply.from_h(request({ "ask" => question }, timeout))
    end

    # Start a new conversation with the assistant.
    def forget_conversation
      send_json({ "forget" => true })
    end

    def get_state(timeout: 10)
      StateEvent.from_h(request({ "state" => true }, timeout))
    end
  end
end
end
