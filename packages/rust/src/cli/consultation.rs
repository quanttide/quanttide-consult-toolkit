//! 咨询单命令的执行：编排输入、仓储、领域变换、渲染与退出码。

use std::process::ExitCode;

use super::command::ConsultationCommand;
use super::execute::CliError;
use super::input::read_consultation;
use super::render::{render_consultation, render_consultation_list, render_consultation_receipt};
use crate::application::{
    ApplicationError, ConsultationFilter, ConsultationRepository, SolutionRepository,
};
use crate::domain::{
    Consultation, ConsultationFeedback, ConsultationStatus, Solution, ValidationError,
};

/// 执行 consultation 命令：输出打到标准输出，错误打到标准错误，运行失败退出码 1。
pub fn execute_consultation(
    command: &ConsultationCommand,
    consultations: &dyn ConsultationRepository,
    solutions: &dyn SolutionRepository,
    source: &str,
) -> ExitCode {
    match run(command, consultations, solutions, source) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

fn run(
    command: &ConsultationCommand,
    consultations: &dyn ConsultationRepository,
    solutions: &dyn SolutionRepository,
    source: &str,
) -> Result<(), CliError> {
    match command {
        ConsultationCommand::List {
            status,
            solution,
            owner,
            urgent,
        } => {
            let filter = ConsultationFilter {
                status: parse_status(status.as_deref())?,
                solution: solution.clone(),
                owner: owner.clone(),
                urgent: *urgent,
            };
            let mut list = consultations.list(&filter)?;
            list.sort_by(|a, b| a.status.cmp(&b.status).then_with(|| a.id.cmp(&b.id)));
            if list.is_empty() {
                println!("没有匹配的咨询");
                return Ok(());
            }
            println!("{}", render_consultation_list(&list, source));
            Ok(())
        }
        ConsultationCommand::Get { id } => {
            let item = get_required(consultations, id)?;
            println!("{}", render_consultation(&item));
            Ok(())
        }
        ConsultationCommand::Create { file } => {
            let item = read_consultation(file)?;
            item.validate_for_create().map_err(validation_error)?;
            let created = consultations.create(&item)?;
            println!("{}", render_consultation_receipt("create", &created));
            Ok(())
        }
        ConsultationCommand::Reply { id, text } => {
            let mut item = get_required(consultations, id)?;
            item.reply_directly(text);
            let saved = save(consultations, &item)?;
            println!("{}", render_consultation_receipt("reply", &saved));
            Ok(())
        }
        ConsultationCommand::Adopt { id, solution } => {
            let mut item = get_required(consultations, id)?;
            let steps = solution_step_count(solutions, solution)?;
            item.adopt(solution, steps);
            let saved = save(consultations, &item)?;
            println!("{}", render_consultation_receipt("adopt", &saved));
            Ok(())
        }
        ConsultationCommand::Check { id, step, undo } => {
            let mut item = get_required(consultations, id)?;
            if *step == 0 {
                return Err(validation_error(ValidationError("step starts from 1")));
            }
            let steps = if item.solution.is_empty() {
                0
            } else {
                solution_step_count(solutions, &item.solution)?
            };
            item.set_step(step - 1, !undo, steps)
                .map_err(validation_error)?;
            let saved = save(consultations, &item)?;
            println!("{}", render_consultation_receipt("check", &saved));
            Ok(())
        }
        ConsultationCommand::Deliver { id, text } => {
            let mut item = get_required(consultations, id)?;
            item.submit_delivery(text).map_err(validation_error)?;
            let saved = save(consultations, &item)?;
            println!("{}", render_consultation_receipt("deliver", &saved));
            Ok(())
        }
        ConsultationCommand::Feedback {
            id,
            result,
            note,
            proof,
        } => {
            let mut item = get_required(consultations, id)?;
            item.submit_feedback(ConsultationFeedback {
                result: result.clone(),
                note: note.clone().unwrap_or_default(),
                proof: proof.clone().unwrap_or_default(),
                author: String::new(),
            })
            .map_err(validation_error)?;
            let saved = save(consultations, &item)?;
            println!("{}", render_consultation_receipt("feedback", &saved));
            Ok(())
        }
        ConsultationCommand::Delete { id } => {
            let item = get_required(consultations, id)?;
            consultations.delete(id)?;
            println!("{}", render_consultation_receipt("delete", &item));
            Ok(())
        }
    }
}

fn parse_status(raw: Option<&str>) -> Result<Option<ConsultationStatus>, CliError> {
    match raw {
        None => Ok(None),
        Some(value) => ConsultationStatus::parse(value).map(Some).ok_or_else(|| {
            validation_error(ValidationError(
                "status must be pending / in_progress / verifying / resolved",
            ))
        }),
    }
}

fn get_required(
    repository: &dyn ConsultationRepository,
    id: &str,
) -> Result<Consultation, CliError> {
    repository.get(id)?.ok_or_else(|| {
        CliError::Application(ApplicationError::ConsultationNotFound {
            target: id.to_string(),
        })
    })
}

/// 保存前按完整领域规则校验，再整条替换；返回存储端回的最新一条（含服务端回填的作者等）。
fn save(
    repository: &dyn ConsultationRepository,
    item: &Consultation,
) -> Result<Consultation, CliError> {
    item.validate().map_err(validation_error)?;
    Ok(repository.update(&item.id, item)?)
}

/// 按方案名取验收标准条数：方案必须存在且唯一。
fn solution_step_count(solutions: &dyn SolutionRepository, name: &str) -> Result<usize, CliError> {
    let matches: Vec<Solution> = solutions
        .list(None)?
        .into_iter()
        .filter(|solution| solution.name == name)
        .collect();
    match matches.as_slice() {
        [] => Err(CliError::Application(ApplicationError::NotFound {
            target: name.to_string(),
        })),
        [one] => Ok(one.criteria().len()),
        many => Err(CliError::Application(ApplicationError::Ambiguous {
            name: name.to_string(),
            count: many.len(),
        })),
    }
}

fn validation_error(error: ValidationError) -> CliError {
    CliError::Application(ApplicationError::Validation(error))
}
