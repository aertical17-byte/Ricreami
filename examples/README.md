# Examples

Runnable ways to drive Ricreami without the GUI.

## `commands.jsonl`

One command per line, exactly the shape `ricreami_command` takes. Pipe a line at a
time into the MCP server, or paste a line into the **MCP / AI** tab of the editor.

```bash
# from the repository root
while IFS= read -r line; do
  printf '%s\n' "{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"tools/call\",\"params\":{\"name\":\"ricreami_command\",\"arguments\":$line}}" \
    | ./target/release/ricreami-mcp --scene examples/scene.ric.json
done < examples/commands.jsonl
```

The MCP server keeps state per process, so for a real session keep one process
open and write one request per line to its stdin.

## `agent-session.md`

A short transcript of an agent building a scene through MCP, useful as a prompt
example or as a smoke test of the tool surface.
