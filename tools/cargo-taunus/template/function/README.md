# {title}

An AI function ({app_id}) for Chat: a small program the language model can call when a question needs it.
`function.json` tells the model its name, what it does and which arguments it takes (a JSON schema); the program
gets the arguments as one JSON object on stdin and writes its result as one JSON object on stdout.

**Experimental:** Chat does not call functions yet, and this format (`"format": 0`) will change.

## Try it

    {run_pc}

The answer is printed as JSON. Change `parameters` in `function.json` and the program together.
