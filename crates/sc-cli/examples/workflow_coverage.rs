//! Markdown projection of the native workflow registry and its adapter evidence.
use sc_cli::replay;
use sc_core::command::CommandWorkflowId;
use sc_store::{parse, MemoryRepository, ProjectStore};
use std::io::{self, Write};

const SKIRT: &str = include_str!("../../../conformance/reference-skirt/session.json");

#[derive(Clone, Copy)]
enum Coverage {
    Verified {
        entry: &'static str,
        test: &'static str,
    },
    Absent {
        reason: &'static str,
        owner: &'static str,
    },
}

fn inspection_digest() -> Result<String, Box<dyn std::error::Error>> {
    let session = parse(SKIRT)?;
    let mut disk = MemoryRepository::new();
    replay(&session, &mut disk).map_err(|error| io::Error::other(error.to_value().to_text()))?;
    let (mut store, _) = ProjectStore::open(disk)?;
    Ok(store.load()?.project.digest())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut out = io::stdout().lock();
    writeln!(
        out,
        "| Workflow | Command class | Authority required | UI | API | MCP | Verified by | State parity |"
    )?;
    writeln!(out, "| --- | --- | --- | --- | --- | --- | --- | --- |")?;
    for workflow in CommandWorkflowId::ALL {
        let inspection = Coverage::Verified {
            entry: "inspect_draft_pieces",
            test: "inspect_only_callers_read_the_same_authored_pieces_before_drawing",
        };
        let metadata_group = Coverage::Absent {
            reason: "The complete registered metadata group has no adapter entry",
            owner: "G5-SHELLS.9.metadata.atomic-adapters",
        };
        let (adapters, parity) = match workflow {
            CommandWorkflowId::InspectPieces => (
                [
                    Coverage::Absent {
                        reason:
                            "Piece inspection lacks end-to-end evidence across supported UI targets",
                        owner: "G5-SHELLS.10",
                    },
                    inspection,
                    inspection,
                ],
                format!(
                    "API and MCP leave the reference Design at `{}`",
                    inspection_digest()?
                ),
            ),
            CommandWorkflowId::EditMetadata | CommandWorkflowId::UndoRedoMetadata => {
                ([metadata_group; 3], "Awaiting adapter execution".to_owned())
            }
            _ => {
                return Err(io::Error::other(format!(
                    "adapter evidence is undeclared for {}",
                    workflow.token()
                ))
                .into());
            }
        };

        let classes = workflow
            .command_classes()
            .iter()
            .map(|class| class.token())
            .collect::<Vec<_>>()
            .join(", ");
        let authority = workflow
            .required_authorities()
            .iter()
            .map(|authority| authority.token())
            .collect::<Vec<_>>()
            .join(", ");
        write!(out, "| {} | {classes} | {authority} |", workflow.token())?;
        let mut tests = Vec::new();
        for adapter in adapters {
            match adapter {
                Coverage::Verified { entry, test } if !entry.is_empty() && !test.is_empty() => {
                    if !tests.contains(&test) {
                        tests.push(test);
                    }
                    write!(out, " `{entry}` |")?;
                }
                Coverage::Absent { reason, owner } if !reason.is_empty() && !owner.is_empty() => {
                    write!(out, " absent ({reason}, `{owner}`) |")?;
                }
                _ => {
                    return Err(io::Error::other(format!(
                        "incomplete adapter evidence for {}",
                        workflow.token()
                    ))
                    .into());
                }
            }
        }
        let verified = if tests.is_empty() {
            "Awaiting adapter tests".to_owned()
        } else {
            tests.join(", ")
        };
        writeln!(out, " {verified} | {parity} |")?;
    }
    Ok(())
}
