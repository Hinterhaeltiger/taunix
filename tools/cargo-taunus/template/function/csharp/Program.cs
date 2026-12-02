// {title} ({app_id}): an AI function. {description}
// The arguments (function.json `parameters`) come as one JSON object on stdin; the result goes to stdout as JSON.
using System;
using System.Text.Json;
using System.Text.Json.Nodes;

static class Function
{
    static JsonObject Call(JsonObject args)
    {
        var who = (string?)args["who"] ?? throw new ArgumentException("\"who\" is missing");
        return new JsonObject { ["greeting"] = $"Hello, {who}!" };
    }

    static int Main()
    {
        try
        {
            var args = JsonNode.Parse(Console.In.ReadToEnd()) as JsonObject ?? throw new ArgumentException("the arguments are not an object");
            Console.WriteLine(Call(args).ToJsonString());
            return 0;
        }
        catch (Exception e) when (e is JsonException or ArgumentException or InvalidOperationException)
        {
            Console.WriteLine(new JsonObject { ["error"] = e.Message }.ToJsonString());
            return 1;
        }
    }
}
