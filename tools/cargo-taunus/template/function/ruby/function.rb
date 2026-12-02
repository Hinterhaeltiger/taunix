# {title} ({app_id}): an AI function. {description}
# The arguments (function.json `parameters`) come as one JSON object on stdin; the result goes to stdout as JSON.
require "json"

def call(args)
  who = args["who"] or raise ArgumentError, "\"who\" is missing"
  { greeting: "Hello, #{who}!" }
end

begin
  puts JSON.generate(call(JSON.parse($stdin.read)))
rescue JSON::ParserError, ArgumentError => e
  puts JSON.generate(error: e.message)
  exit 1
end
