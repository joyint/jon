// Jon - Natural language interface for Joy and Jyn. Delegates to jon-cli (CLI
// mode).

fn main() -> anyhow::Result<()> {
    jon_cli::run()
}
