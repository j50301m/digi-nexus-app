//! A witnessed repeat is stoppable only when an actual alternative drains its processing.
use super::loop_processing::ProcessingResume;
use super::{ProbeRun, Sim};
use crate::decision::gateway::DecisionScope;
use crate::decision::loop_count;
use crate::*;

use super::loop_certificate::{HistoryMatch, LoopSnapshot, LoopTrace, LoopTransition};

#[derive(Default)]
pub(super) struct OptionalCycle {
    trace: Option<LoopTrace>,
    transitions: Vec<LoopTransition>,
    cursor: usize,
    power: usize,
    distance: usize,
    unproven: Option<Vec<u8>>,
}

pub(super) enum CycleDisposition {
    Continue,
    FreshRepeat,
    Finished,
}

struct StopMethod {
    chooser: Pid,
    pivot: Option<usize>,
    answers: Vec<Answer>,
    question: Decision,
    description: PromptText,
    last_step: PromptText,
    ending: Vec<u8>,
}

impl OptionalCycle {
    pub(super) fn handle(
        &mut self,
        sim: &mut Sim<'_>,
        resume: &ProcessingResume,
        mut checked: Option<&mut super::security::CheckedSecurity<'_>>,
        eligible: bool,
        state: Option<LoopSnapshot>,
    ) -> Result<CycleDisposition, NeedDecision> {
        if !eligible {
            self.trace = None;
            self.power = 0;
            self.distance = 0;
            self.transitions.clear();
            self.unproven = None;
            return Ok(CycleDisposition::Continue);
        }
        let Some(state) = state else {
            self.trace = None;
            return Ok(CycleDisposition::Continue);
        };
        let key = state.key.clone();
        self.distance = self.distance.saturating_add(1);
        if self.trace.is_none() {
            self.remember(state, sim.used);
            return Ok(CycleDisposition::Continue);
        }
        let Some(trace) = self.trace.as_mut() else {
            return Ok(CycleDisposition::Continue);
        };
        let transitions = std::mem::take(&mut self.transitions);
        if trace.append_batch(transitions, state.clone()).is_err() {
            self.trace = None;
            return Ok(CycleDisposition::Continue);
        }
        if !matches!(trace.close(), Ok(Some(_))) {
            if self.distance >= self.power {
                self.remember(state, sim.used);
            }
            return Ok(CycleDisposition::Continue);
        }
        let start = self.cursor;
        let Some(observed) = sim.answers.get(start..sim.used) else {
            return Ok(CycleDisposition::Continue);
        };
        let Ok(identity) = trace.procedure(&sim.loop_births) else {
            if !sim.game.stopped_loops.is_empty() {
                sim.fault.set(Some(EngineFault::PendingEffectsTooLong {
                    limit: super::loops::PENDING_STEPS_CAP,
                }));
                return Ok(CycleDisposition::Finished);
            }
            return Ok(CycleDisposition::Continue);
        };
        let legacy = trace.legacy_identity();
        match identity.check_history(&sim.game.stopped_loops, legacy.as_deref()) {
            HistoryMatch::Fresh => {}
            HistoryMatch::Stopped => {
                sim.fault.set(Some(EngineFault::LoopRestartForbidden));
                return Ok(CycleDisposition::Finished);
            }
            HistoryMatch::Unknown => {
                sim.fault.set(Some(EngineFault::PendingEffectsTooLong {
                    limit: super::loops::PENDING_STEPS_CAP,
                }));
                return Ok(CycleDisposition::Finished);
            }
        }
        if start == sim.used {
            return Ok(CycleDisposition::FreshRepeat);
        }
        let Ok(period) = trace.next_answers(observed) else {
            return Ok(CycleDisposition::FreshRepeat);
        };
        let Ok(attempt) = serde_json::to_vec(&(&key, &period)) else {
            return Ok(CycleDisposition::FreshRepeat);
        };
        if self.unproven.as_ref() == Some(&attempt) {
            self.remember(state, sim.used);
            return Ok(CycleDisposition::FreshRepeat);
        }
        let mut methods = Vec::new();
        let complete = sim.loop_routes(
            &period,
            &state,
            start,
            resume,
            checked.as_deref(),
            &mut methods,
        );
        let participants = sim.decisions.loop_choosers(start, sim.used);
        let all_stoppers = !participants.is_empty()
            && participants
                .iter()
                .all(|chooser| methods.iter().any(|method| method.chooser == *chooser));
        if (!complete && !all_stoppers) || methods.is_empty() {
            if complete && methods.is_empty() {
                // §18-3-2: every legal continuation returns to the certified state.
                sim.game.result = Some(GameResult::Draw);
                sim.game.pending.clear();
                return Ok(CycleDisposition::Finished);
            }
            self.unproven = Some(attempt);
            self.remember(state, sim.used);
            return Ok(CycleDisposition::FreshRepeat);
        }
        let mut declarations = Vec::new();
        for player in [sim.game.turn, 1usize.saturating_sub(sim.game.turn)] {
            if let Some(method) = methods.iter().find(|method| method.chooser == player) {
                declarations.push((player, sim.declare_loop_count(method)?));
            }
        }
        let Some((mut player, mut count)) = declarations.first().cloned() else {
            return Ok(CycleDisposition::FreshRepeat);
        };
        for (other, other_count) in declarations.into_iter().skip(1) {
            // Equal declarations retain the first stopper in turn order.
            if loop_count::compare(&count, &other_count) == std::cmp::Ordering::Greater {
                player = other;
                count = other_count;
            }
        }
        let available: Vec<&StopMethod> = methods
            .iter()
            .filter(|method| method.chooser == player)
            .collect();
        let selected = sim.choose_loop_stop(player, &available)?;
        let Some(method) = available.get(selected) else {
            return Ok(CycleDisposition::FreshRepeat);
        };
        // Full periods preserve the certified rules state, up to reference renaming.
        sim.apply_loop_stop(method, resume, checked.as_deref_mut());
        if sim.fault.get().is_none() {
            let saved = self.trace.as_ref().and_then(|trace| {
                identity
                    .saved(
                        &sim.loop_births,
                        trace,
                        sim.game,
                        &sim.decisions,
                        checked.as_deref(),
                    )
                    .ok()
            });
            if let Some(saved) = saved {
                sim.game.stopped_loops.insert(saved);
                sim.events.push(ClientEvent::LoopStopped {
                    player,
                    repetitions: count,
                });
            } else {
                sim.fault.set(Some(EngineFault::PendingEffectsTooLong {
                    limit: super::loops::PENDING_STEPS_CAP,
                }));
            }
        }
        Ok(CycleDisposition::Finished)
    }

    fn remember(&mut self, state: LoopSnapshot, cursor: usize) {
        self.trace = LoopTrace::start(state).ok();
        self.transitions.clear();
        self.cursor = cursor;
        self.power = self.power.saturating_mul(2).max(1);
        self.distance = 0;
    }

    pub(super) fn record_step(
        &mut self,
        pending: Option<&PendingEffect>,
        answers: &[Answer],
        start: usize,
        end: usize,
        execution: Result<
            Vec<super::loop_execution::ExecutionFact>,
            crate::internals::loop_references::Uncertified,
        >,
    ) {
        if self.trace.is_none() {
            return;
        }
        if let (Some(answers), Ok(execution)) = (answers.get(start..end), execution) {
            if self.transitions.len() >= super::loops::PENDING_STEPS_CAP {
                self.trace = None;
                self.transitions.clear();
            } else {
                self.transitions
                    .push(LoopTransition::executed(pending, answers, execution));
            }
        } else {
            self.trace = None;
            self.transitions.clear();
        }
    }
}

impl Sim<'_> {
    fn loop_probe(&self, chooser: Pid, pivot: Option<usize>) -> ProbeRun {
        let mut probe = ProbeRun::new(chooser, self.used);
        probe.deep = pivot.is_none();
        if let Some(pivot) = pivot {
            probe.answer_index = self.used.saturating_add(pivot);
        }
        probe.effect_stop = false;
        probe.hidden_stop = true;
        probe.read_stop = true;
        probe
    }

    fn declare_loop_count(&mut self, method: &StopMethod) -> Result<String, NeedDecision> {
        let source = &method.question;
        if let Some(count) = self.read_answer(
            DecisionScope::default(),
            source.chooser,
            None,
            None,
            |answer| match answer {
                Answer::LoopCount(text) => loop_count::canonical(text),
                _ => None,
            },
        ) {
            return Ok(count);
        }
        let mut prompt = source.prompt.clone();
        prompt.processing_label = None;
        prompt.intent = PickIntent::DeclareNumber;
        let step = &method.description;
        prompt.label = Some(PromptText::owned(
            format!(
                "This processing repeats. You can stop it using this method: {} Declare how many more repetitions to perform before stopping.",
                step.en
            ),
            format!(
                "この処理は繰り返されます。次の手段で停止できます：{} 停止するまでの繰り返す回数を宣言してください。",
                step.ja
            ),
            format!(
                "這段處理會重複。你可以用以下方法停止：{} 請宣告停止前還要重複幾次。",
                step.zh_hant
            ),
            format!(
                "这段处理会重复。你可以用以下方法停止：{} 请宣告停止前还要重复几次。",
                step.zh_hans
            ),
        ));
        Err(NeedDecision::new(Decision {
            chooser: source.chooser,
            kind: DecisionKind::DeclareLoopCount,
            prompt,
        }))
    }

    fn choose_loop_stop(
        &mut self,
        player: Pid,
        methods: &[&StopMethod],
    ) -> Result<usize, NeedDecision> {
        if methods.len() == 1 {
            return Ok(0);
        }
        if let Some(index) = self.read_answer(
            DecisionScope::default(),
            player,
            None,
            None,
            |answer| match answer {
                Answer::Number(index) => {
                    usize::try_from(*index).ok().filter(|&i| i < methods.len())
                }
                _ => None,
            },
        ) {
            return Ok(index);
        }
        let labels = methods
            .iter()
            .map(|method| {
                let p = &method.question.prompt;
                let label = &method.description;
                let source = p.source.as_deref().unwrap_or("");
                PromptText::owned(
                    format!("{source} — {}", label.en),
                    format!("{source} — {}", label.ja),
                    format!("{source}：{}", label.zh_hant),
                    format!("{source}：{}", label.zh_hans),
                )
            })
            .collect();
        Err(NeedDecision::new(Decision {
            chooser: player,
            kind: DecisionKind::ChooseMode {
                labels,
                decline: None,
                target_iids: methods
                    .iter()
                    .map(|m| m.question.prompt.source_iid)
                    .collect(),
            },
            prompt: DecisionPrompt::system_with_label(
                PickIntent::Choose,
                PromptText::new(
                    "Choose how to stop the loop",
                    "ループを停止する手段を選んでください",
                    "選擇使循環停止的方法",
                    "选择使循环停止的方法",
                ),
            ),
        }))
    }

    fn apply_loop_stop(
        &mut self,
        method: &StopMethod,
        resume: &ProcessingResume,
        checked: Option<&mut super::security::CheckedSecurity<'_>>,
    ) {
        let Some(prefix) = self.answers.get(..self.used) else {
            return;
        };
        let mut answers = prefix.to_vec();
        answers.extend_from_slice(&method.answers);
        let mut game = self.game.clone();
        let mut sim = Sim::new(&mut game, self.registry, &answers);
        sim.loop_births = self.loop_births.clone();
        sim.used = self.used;
        sim.decisions = self.decisions.clone();
        sim.read_invocations = self.read_invocations;
        sim.probe = Some(self.loop_probe(method.chooser, method.pivot));
        sim.record_frames = self.record_frames;
        let execution = sim.loop_execution.begin();
        let mut checked_state = checked
            .as_deref()
            .map(super::security::CheckedSecurity::fork);
        let mut checked_window = checked_state.as_mut().map(|state| state.window());
        if sim
            .resume_processing(resume.clone(), checked_window.as_mut())
            .is_err()
            || sim.fault.get().is_some()
            || sim.used != answers.len()
        {
            self.fault
                .set(sim.fault.get().or(Some(EngineFault::PendingEffectsTooLong {
                    limit: super::loops::PENDING_STEPS_CAP,
                })));
            return;
        }
        self.loop_execution.append(execution.finish());
        let events = sim.take_events();
        let offset = self.events.len();
        self.events.append(&events);
        self.refusals.append(&mut sim.refusals);
        self.notes.append(&mut sim.notes);
        for mut frame in sim.take_frames() {
            frame.events_len = frame.events_len.saturating_add(offset);
            self.frames.push(frame);
        }
        self.decisions = sim.decisions.clone();
        self.read_invocations = sim.read_invocations;
        self.loop_births = sim.loop_births.clone();
        self.decisions.retire_generated_answers(self.used);
        drop(sim);
        *self.game = game;
        if let (Some(state), Some(checked)) = (checked_state, checked) {
            state.commit(checked);
        }
    }
}

#[derive(Clone)]
struct StopControl {
    chooser: Pid,
    question: Decision,
    description: PromptText,
    last_step: PromptText,
    crossed: bool,
}
enum LoopRoute {
    Repeats,
    Ends(Vec<u8>),
    Question(Box<Decision>, bool),
    Invalid,
    Unknown,
}
struct RouteSearch<'a> {
    resume: ProcessingResume,
    checked: Option<super::security::CheckedSecurityState>,
    target: &'a LoopSnapshot,
    period: &'a [Answer],
    nodes: usize,
    pivot: Option<usize>,
    work: std::rc::Rc<std::cell::Cell<usize>>,
    methods: &'a mut Vec<StopMethod>,
}

impl Sim<'_> {
    fn loop_routes(
        &self,
        period: &[Answer],
        target: &LoopSnapshot,
        start: usize,
        resume: &ProcessingResume,
        checked: Option<&super::security::CheckedSecurity<'_>>,
        methods: &mut Vec<StopMethod>,
    ) -> bool {
        #[cfg(test)]
        let _quiet = crate::trace::suppress();
        let mut search = RouteSearch {
            resume: resume.clone(),
            checked: checked.map(super::security::CheckedSecurity::fork),
            target,
            period,
            nodes: 256,
            pivot: None,
            work: std::rc::Rc::new(std::cell::Cell::new(super::loops::PENDING_STEPS_CAP)),
            methods,
        };
        let mut prefix = Vec::new();
        let route = self.loop_route(&prefix, self.game.turn, &search);
        let complete =
            self.walk_loop_routes(&mut prefix, &mut Vec::new(), None, route, &mut search);
        if !complete {
            // Each pivot reuses the witnessed history, then protects every new read after the alternative.
            for (cursor, chooser) in self.decisions.loop_choices(start, self.used) {
                let offset = cursor.saturating_sub(start);
                let Some(before) = period.get(..offset) else {
                    continue;
                };
                search.pivot = Some(offset);
                search.nodes = 256;
                search.work.set(super::loops::PENDING_STEPS_CAP);
                let mut prefix = before.to_vec();
                let route = self.loop_route(&prefix, chooser, &search);
                if matches!(&route, LoopRoute::Question(question, _) if question.chooser == chooser)
                {
                    self.walk_loop_routes(&mut prefix, &mut Vec::new(), None, route, &mut search);
                }
            }
        }
        complete
    }

    fn loop_route(&self, prefix: &[Answer], chooser: Pid, search: &RouteSearch<'_>) -> LoopRoute {
        let Some(real) = self.answers.get(..self.used) else {
            return LoopRoute::Unknown;
        };
        let mut answers = real.to_vec();
        answers.extend_from_slice(prefix);
        let mut game = self.game.clone();
        let mut sim = Sim::new(&mut game, self.registry, &answers);
        sim.loop_births = self.loop_births.clone();
        sim.used = self.used;
        sim.decisions = self.decisions.clone();
        sim.read_invocations = self.read_invocations;
        let mut probe = self.loop_probe(chooser, search.pivot);
        probe.loop_cycle = Some(super::loops::CycleProbe {
            target: search.target.clone(),
            returned: false,
            exhausted: false,
            budget: search.work.clone(),
        });
        sim.probe = Some(probe);
        let mut checked_state = search.checked.clone();
        let mut checked = checked_state.as_mut().map(|state| state.window());
        let needed = sim
            .resume_processing(search.resume.clone(), checked.as_mut())
            .err();
        if sim.fault.get().is_some()
            || sim.probe.as_ref().is_some_and(|p| {
                p.hidden_exit
                    || p.ordering_stop
                    || p.loop_cycle.as_ref().is_some_and(|cycle| cycle.exhausted)
            })
        {
            return LoopRoute::Unknown;
        }
        if sim.used != answers.len() {
            return LoopRoute::Invalid;
        }
        if sim
            .probe
            .as_ref()
            .and_then(|p| p.loop_cycle.as_ref())
            .is_some_and(|cycle| cycle.returned)
        {
            return LoopRoute::Repeats;
        }
        if let Some(needed) = needed {
            let unordered = sim.decisions.is_unordered(sim.used);
            return LoopRoute::Question(needed.0, unordered);
        }
        if sim.pending_batch(search.resume.after).is_some() {
            return LoopRoute::Unknown;
        }
        super::loops::processing_state(&sim, search.resume.after, checked.as_ref())
            .map_or(LoopRoute::Unknown, LoopRoute::Ends)
    }

    fn walk_loop_routes(
        &self,
        prefix: &mut Vec<Answer>,
        instructions: &mut Vec<(Pid, PromptText)>,
        control: Option<StopControl>,
        route: LoopRoute,
        search: &mut RouteSearch<'_>,
    ) -> bool {
        if search.nodes == 0 || prefix.len() > 64 {
            return false;
        }
        search.nodes = search.nodes.saturating_sub(1);
        match route {
            LoopRoute::Repeats | LoopRoute::Invalid => true,
            LoopRoute::Unknown => false,
            LoopRoute::Ends(ending) => {
                let Some(control) = control.filter(|control| !control.crossed) else {
                    return false;
                };
                if !search.methods.iter().any(|method| {
                    method.chooser == control.chooser
                        && method.question.prompt == control.question.prompt
                        && method.last_step == control.last_step
                        && method.ending == ending
                }) {
                    search.methods.push(StopMethod {
                        chooser: control.chooser,
                        pivot: search.pivot,
                        answers: prefix.clone(),
                        question: control.question,
                        description: control.description,
                        last_step: control.last_step,
                        ending,
                    });
                }
                true
            }
            LoopRoute::Question(question, unordered) => {
                let question = *question;
                let mut answers = Vec::new();
                let supported =
                    if let DecisionKind::ChoosePendingEffect { options } = &question.kind {
                        for index in 0..options.len().saturating_add(2) {
                            let Ok(index) = i32::try_from(index) else {
                                return false;
                            };
                            answers.push(Answer::Number(index));
                            if answers.len() > search.nodes {
                                return false;
                            }
                        }
                        true
                    } else {
                        crate::decision::candidates::visit_answers(
                            &question.kind,
                            unordered,
                            &mut |answer| {
                                answers.push(answer);
                                answers.len() > search.nodes
                            },
                        )
                    };
                if !supported || answers.len() > search.nodes {
                    return false;
                }
                let mut routes = Vec::new();
                for answer in answers {
                    prefix.push(answer.clone());
                    let chooser = control.as_ref().map_or(question.chooser, |c| c.chooser);
                    let route = self.loop_route(prefix, chooser, search);
                    prefix.pop();
                    if !matches!(route, LoopRoute::Invalid) {
                        routes.push((answer, route));
                    }
                }
                if routes.is_empty() {
                    return false;
                }
                let choice = routes.len() > 1;
                let mut complete = true;
                for (answer, route) in routes {
                    let differs = search.period.get(prefix.len()) != Some(&answer);
                    let last_step = stop_description(&question, &answer);
                    instructions.push((question.chooser, last_step.clone()));
                    let mut next = control.clone();
                    if let Some(control) = &mut next {
                        if control.chooser == question.chooser {
                            control.question = question.clone();
                            control.last_step = last_step.clone();
                            control.description =
                                stopping_instructions(instructions, control.chooser);
                        } else if choice {
                            control.crossed = true;
                        }
                    } else if differs {
                        next = Some(StopControl {
                            chooser: question.chooser,
                            question: question.clone(),
                            description: stopping_instructions(instructions, question.chooser),
                            last_step,
                            crossed: false,
                        });
                    }
                    prefix.push(answer);
                    complete &= self.walk_loop_routes(prefix, instructions, next, route, search);
                    prefix.pop();
                    instructions.pop();
                }
                complete
            }
        }
    }
}

fn stopping_instructions(steps: &[(Pid, PromptText)], chooser: Pid) -> PromptText {
    // Historical choices made by the other player can contain private information.
    let own = steps
        .iter()
        .filter(|(player, _)| *player == chooser)
        .map(|(_, step)| step)
        .collect::<Vec<_>>();
    if let [only] = own.as_slice() {
        return (*only).clone();
    }
    let text = |language: fn(&PromptText) -> &str| {
        own.iter()
            .enumerate()
            .map(|(index, step)| format!("{}. {}", index.saturating_add(1), language(step).trim()))
            .collect::<Vec<_>>()
            .join(" → ")
    };
    PromptText::owned(
        text(|step| &step.en),
        text(|step| &step.ja),
        text(|step| &step.zh_hant),
        text(|step| &step.zh_hans),
    )
}

fn stop_description(question: &Decision, answer: &Answer) -> PromptText {
    if let (DecisionKind::ChoosePendingEffect { options }, Answer::Number(index)) =
        (&question.kind, answer)
        && let Ok(index) = usize::try_from(*index)
    {
        if let Some(effect) = options.get(index) {
            let card = &effect.card;
            return PromptText::owned(
                format!("Resolve {card}'s effect"),
                format!("{card}の効果を処理する"),
                format!("處理{card}的效果"),
                format!("处理{card}的效果"),
            );
        }
        if index == options.len() {
            return PromptText::new(
                "Use the default effect order",
                "既定の順序で効果を処理する",
                "依預設順序處理效果",
                "按默认顺序处理效果",
            );
        }
        return PromptText::new(
            "Decline optional effects",
            "任意の効果を発揮しない",
            "不發動可選效果",
            "不发动可选效果",
        );
    }
    let label = question
        .prompt
        .processing_label
        .as_ref()
        .or(question.prompt.label.as_ref())
        .cloned()
        .unwrap_or_else(|| PromptText::uniform(question.prompt.source.clone().unwrap_or_default()));
    if let (DecisionKind::ChooseMode { labels, .. }, Answer::Number(index)) =
        (&question.kind, answer)
        && let Some(label) = usize::try_from(*index)
            .ok()
            .and_then(|index| labels.get(index))
    {
        return label.clone();
    }
    if matches!(answer, Answer::Bool(false) | Answer::Optional(None)) {
        return PromptText::owned(
            format!("Skip: {}", label.en),
            format!("行わない：{}", label.ja),
            format!("略過：{}", label.zh_hant),
            format!("略过：{}", label.zh_hans),
        );
    }
    if matches!(answer, Answer::Bool(true)) {
        return PromptText::owned(
            format!("Choose Yes: {}", label.en),
            format!("「はい」を選ぶ：{}", label.ja),
            format!("選擇「是」：{}", label.zh_hant),
            format!("选择「是」：{}", label.zh_hans),
        );
    }
    let selected = match answer {
        Answer::Bool(true) => String::new(),
        Answer::Iids(ids) => ids
            .iter()
            .map(|id| format!("#{id}"))
            .collect::<Vec<_>>()
            .join(", "),
        Answer::Indices(indices) => indices
            .iter()
            .map(|i| i.saturating_add(1).to_string())
            .collect::<Vec<_>>()
            .join(", "),
        Answer::Number(number) => number.saturating_add(1).to_string(),
        Answer::RoleIndices(roles) => roles
            .iter()
            .map(|role| {
                role.iter()
                    .map(|i| i.saturating_add(1).to_string())
                    .collect::<Vec<_>>()
                    .join(", ")
            })
            .collect::<Vec<_>>()
            .join("; "),
        Answer::Optional(Some(answer)) => return stop_description(question, answer),
        _ => String::new(),
    };
    PromptText::owned(
        format!("{} {selected}", label.en),
        format!("{} {selected}", label.ja),
        format!("{} {selected}", label.zh_hant),
        format!("{} {selected}", label.zh_hans),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stopping_instructions_do_not_disclose_the_other_players_prior_private_choices() {
        let steps = vec![
            (1, PromptText::uniform("OPPONENT SECRET")),
            (0, PromptText::uniform("Continue")),
            (0, PromptText::uniform("Stop")),
        ];
        let label = stopping_instructions(&steps, 0);
        for text in [&label.en, &label.ja, &label.zh_hant, &label.zh_hans] {
            assert!(!text.contains("SECRET"));
            assert!(text.contains("1. Continue"));
            assert!(text.contains("2. Stop"));
        }
    }
}
