use super::super::*;

pub(crate) fn run(args: &Args) -> Result<i32> {
    if args.command.len() != 1 {
        return Err(err(2, "Usage: agentctl doctor"));
    }
    let workspace = selected()?;
    let mut progress = if !args.json && !args.quiet {
        console::tui::Progress::start(
            "DOCTOR",
            &workspace.project_id,
            &[
                "Validate project configuration",
                "Check repository and workspace state",
                "Resolve profiles and skills",
                "Compare managed files and links",
                "Check native agent registrations",
                "Summarize findings",
            ],
        )?
    } else {
        None
    };
    let mut stage = 0usize;
    let (checks, code) = workspace::doctor_with_progress(&workspace, &mut |message| {
        if let Some(view) = &mut progress {
            if stage > 0 {
                view.advance()?;
            }
            view.note(message)?;
        }
        stage += 1;
        Ok(())
    })?;
    if let Some(view) = &mut progress {
        view.note(format!(
            "{} checks · {} failed",
            checks.len(),
            checks.iter().filter(|c| c.status == "FAIL").count()
        ))?;
        view.complete()?;
    }
    drop(progress);
    emit(
        args,
        "doctor",
        json!({"workspace": workspace.project_id,
                "status": if code == 0 { "valid" } else { "drift" }, "checks": checks}),
        code,
    );
    Ok(code)
}
