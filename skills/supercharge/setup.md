# Setting a project up

Read the code and the docs that exist. Write the settings block and the docs below, then stop: ask the human to check them, with your questions in the same message, each with your default, and say that `go` starts the plan. Ask only what you can't find out: the business, the intent, the rules that matter.

Keep every doc short, and true today. Plans and history live in specs, ADRs and git.

- `AGENTS.md`, at the root: how to run, test and review the project, and the settings. "How to review" says how to start it with sample data and how a test login is made, never the credentials.
- `docs/PRODUCT.md`: what it does, for whom, and the core user flows.
- `docs/ARCHITECTURE.md`: how it's built, and the external services, each with whether it has a fake.
- `docs/BUSINESS.md`, `docs/DESIGN.md`: only when there is something to say.

What the human wrote in a doc is binding: refine the wording, not the meaning.
