//! (ai) MCP: lets Claude Code, Codex or any MCP client read agreements and post reviews, running on the
//! user's own AI subscription. Speaks MCP's Streamable HTTP transport with plain JSON replies (no SSE),
//! which is all a stateless request/response server needs. Tools only call other domains' ops and status.

pub mod handler;
mod tools;
