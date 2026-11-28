//! Classify each operation's protection checks and how their answers affect execution.
//! Shared leave funnels keep checks needed by callers outside the op dispatcher.

use crate::Iid;
use crate::StackTopDestination;
use crate::card_def::{CountSubject, NeedDecision};
use crate::op::{Declared, DigiEggReturnSource, Op, RevealRoute};
use crate::state::TrashDigivolutionShape;

/// A shared protection reader.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Question {
    /// `Sim::immune_to_current_effect` — "isn't affected by your opponent's Digimon/Option effects".
    CurrentEffect,
    /// `Sim::immune_to_stack_trash` — "your opponent's effects can't trash this Digimon's stacked
    /// cards" (Q4563: both the cards above and the cards below).
    StackTrash {
        pile: Pile,
        guard: GuardAnswer,
        redirect: RedirectAnswer,
    },
    /// `Sim::immune_to_return` — "can't be returned to the hand or deck by your opponent's effects".
    Return,
    /// Returns of individual stacked cards, distinct from whole-Digimon returns.
    StackReturn,
    /// `Sim::immune_to_dp_reduction` — "can't have its DP reduced".
    DpReduction,
    /// `Sim::immune_to_dedigivolve` — "isn't affected by <De-Digivolve> effects", regardless of side.
    DeDigivolve,
}

/// What a "yes" changes about the op.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Shape {
    /// The answer decides whether the op happens at all.
    YesNo(Refused),
    /// The op happens either way; the answer changes which of the cards it names it touches.
    WhichCards,
    /// Behaviour is identical either way. The answer only decides whether a battle-log line is
    /// written, because a modifier that landed dormant has not happened yet (§15-15-5, Q6274).
    LogOnly,
    /// Store the timed modifier, but report no current effect and explain the protection.
    StoreInactive,
}

/// Whether the question is asked unconditionally, or only for a payload that would actually do the
/// prohibited thing. A printed "can't have its DP reduced" stops a reduction and nothing else, so
/// flattening these to "always asks" would block DP being raised.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Condition {
    /// Asked whenever the op runs.
    Always,
    /// Negative delta on a card with DP; DP-less targets fail eligibility (§2-5-3).
    ReducesDpItHas,
    /// A DP change requires a target that currently has DP.
    ChangesDpItHas,
}

/// Where in the engine the question is asked from — which decides whether the checkpoint is able
/// to own it at all.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum AskedFrom {
    /// The op's own handler, which nothing but the dispatcher reaches. The checkpoint can take it.
    TheOpsOwnHandler,
    /// A helper the op shares with callers that never pass through the dispatcher. `Sim::delete`
    /// has fifteen callers and exactly one of them is `Op::Delete`; the rest are battle, the §17
    /// DP-zero check, ＜Decoy＞, ＜Overclock＞ and end-of-turn cleanup. Hoisting the question to
    /// the checkpoint would cover the one and leave the fourteen asking somewhere else, so the
    /// engine would ask in two places instead of one — the exact scattering being removed. The
    /// helper already IS the single funnel for all fifteen, so the question stays inside it.
    ASharedFunnel,
}

/// One question, about one card the op names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Ask {
    pub card: Iid,
    pub question: Question,
    pub condition: Condition,
    pub asked_from: AskedFrom,
}

impl Ask {
    /// Whether the protection checkpoint is the thing that asks this.
    ///
    /// A question asked from a shared funnel has callers the dispatcher never sees, so hoisting it
    /// would leave the engine asking twice — that one stays where it is. Of the rest, the
    /// checkpoint owns every shape, because each is something it can hand on as an INSTRUCTION: a
    /// [`Shape::YesNo`] it refuses, a [`Shape::WhichCards`] it takes out of the op, and a
    /// [`Shape::LogOnly`] it passes on as "say nothing about these cards" — never as the protection
    /// itself, which would be the same question back in the handler under another name.
    ///
    /// Nor is a [`Condition`] a reason to leave one behind: the checkpoint evaluates it
    /// (`Sim::condition_holds`) before asking, which is the only place that can, since the answer
    /// depends on the op's payload and on the board rather than on the question.
    ///
    /// What is left is therefore not a shape at all, but a place: a question asked from a funnel
    /// the dispatcher does not own.
    pub(crate) fn settled_at_the_checkpoint(&self) -> bool {
        self.asked_from == AskedFrom::TheOpsOwnHandler
    }
}

/// What the op's own handler reports when a whole-target answer stops the op — the report the
/// checkpoint hands back in the handler's place, so a refused op is not something its caller has
/// to interpret.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Refused {
    /// `OpReport::Failed`: the op did not happen, and its caller reads a boolean. This is what
    /// `OpReport::taken_if(false)` produces, which is how every guarded handler in the engine
    /// spells it.
    NothingHappened,
    /// A digivolution-card count with `complete` judged by the op's own [`Declared`]: the caller
    /// counts digivolution cards rather than reading a boolean, because a "by trashing N" cost is
    /// met only when the declaration is (Q2006). `Failed` carries no count at all, so these
    /// cannot borrow the answer above.
    NoneOfTheDigivolutionCards { host: Iid, declared: Declared },
    /// `OpReport::Counted { subject, actual: 0, complete: false }`: the caller counts SOMETHING
    /// ELSE than a "by trashing N" number — a ＜De-Digivolve＞ peel (Q4563 keeps it apart from
    /// the digivolution-card count) — and a whole-op refusal still owes it that count, as zero.
    NoneOfTheCount { subject: CountSubject },
}

/// Why an op that names a card asks nothing about it.
///
/// This exists so that "asks nothing" is a value someone had to write, distinct from "names no
/// card" — the two are indistinguishable in a comment and identical in a wildcard arm.
///
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Silence {
    /// Each member checks its own actual target before the batch commits.
    CheckedByMembers,
    /// §4-9: processing acts on the independent Link card, not its host.
    LinkCardIsTheSubject,
    /// §15-15-5 (Q6274/Q6276): the op installs a TIMED modifier, and the rules require one to land
    /// on a protected card and sleep until the protection lapses. `collect_modifiers` re-asks at
    /// every read. Asking here would block what must land.
    LandsDormantInstead,
    /// §11: the op declares an attack, and the card it names is the attacker — its own action, not
    /// an effect landing on it. What the DEFENDER holds against an attack is asked where the attack
    /// is: "can't be attacked" (§11-2-7, `Sim::cannot_be_attacked`) at target selection, and
    /// battle-deletion immunity in `Sim::delete` under `Cause::Battle` (§14).
    AnAttackNotAnEffect,
    /// The op only records a leave for a later turn-end. The leave runs when the queue drains
    /// (`Sim::apply_pending_eot_deletes`, `Sim::drain_future_leaves`), through `Sim::delete` or
    /// `Op::ReturnToHand`'s own plan, with the scheduling effect's controller as the acting player
    /// (§15-1-3 keys on it) — so the protection the card holds AT THAT MOMENT answers, which is the
    /// one that must: a protection gained or lost in between counts. Asking here as well would
    /// answer a turn early about a state that can change.
    AskedWhenTheQueueDrains,
    /// Q6279: a battle compares DP by rule, even when an effect initiates it.
    ABattleNotAnEffect,
}

trait NoFieldOperand {}
macro_rules! no_field_operands {
    ($($kind:ty),* $(,)?) => { $(impl NoFieldOperand for $kind {})* };
}
no_field_operands!(
    usize,
    u8,
    i32,
    bool,
    String,
    crate::CardZone,
    crate::Zone,
    crate::Duration,
    crate::TurnEnd,
    crate::RevealBatch,
    crate::DeckOffset,
    crate::Payment,
    crate::PromptRef,
    crate::AuraSide,
    crate::FieldRecipient,
    crate::Kw,
    crate::Restriction,
    crate::AttackTarget,
    crate::RevealedCardReceipt,
    crate::DnaSource,
    crate::CardType,
    crate::OptionUseSource,
    crate::DigivolveDiscountCond,
    crate::PendingDigisorptionWindow,
    crate::AuraRecipient,
    crate::AttackUnsuspendedScope,
    crate::Immunity,
    crate::EffectInvocation,
    crate::When,
    crate::XrosMaterial,
);
impl<T: NoFieldOperand> NoFieldOperand for Vec<T> {}
impl<T: NoFieldOperand> NoFieldOperand for Option<T> {}
impl<T: NoFieldOperand, const N: usize> NoFieldOperand for [T; N] {}
impl<A: NoFieldOperand, B: NoFieldOperand> NoFieldOperand for (A, B) {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct NoFieldOperands {
    _private: (),
}

/// What `Sim::apply_op` would have to ask before running `op`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Plan {
    /// Every operand has a non-target role.
    NamesNoCard(NoFieldOperands),
    /// The op names these cards and asks nothing about them.
    Silent { named: Vec<Iid>, why: Silence },
    /// The op names these cards and asks these questions. `named` is every card the op names;
    /// `asks` may be shorter, and is never longer than the questions the code really asks.
    /// One disposition applies to every question; a stopping disposition carries its report.
    Asks {
        named: Vec<Iid>,
        asks: Vec<Ask>,
        shape: Shape,
    },
}

impl Plan {
    fn no_cards(_operands: &[&dyn NoFieldOperand]) -> Self {
        Self::NamesNoCard(NoFieldOperands { _private: () })
    }

    fn silent(named: Vec<Iid>, why: Silence) -> Self {
        Plan::Silent { named, why }
    }

    fn asks(named: Vec<Iid>, asks: Vec<Ask>, shape: Shape) -> Self {
        Plan::Asks { named, asks, shape }
    }

    fn current_effect(named: Vec<Iid>) -> Self {
        let asks = named
            .iter()
            .map(|&card| Ask {
                card,
                question: Question::CurrentEffect,
                condition: Condition::Always,
                asked_from: AskedFrom::TheOpsOwnHandler,
            })
            .collect();
        Self::asks(named, asks, Shape::YesNo(Refused::NothingHappened))
    }

    fn current_effect_members(named: Vec<Iid>) -> Self {
        let asks = named
            .iter()
            .map(|&card| Ask {
                card,
                question: Question::CurrentEffect,
                condition: Condition::Always,
                asked_from: AskedFrom::TheOpsOwnHandler,
            })
            .collect();
        Self::asks(named, asks, Shape::WhichCards)
    }

    fn stack_return(host: Iid, refused: Refused) -> Self {
        Self::asks(
            vec![host],
            [Question::StackReturn]
                .into_iter()
                .map(|question| Ask {
                    card: host,
                    question,
                    condition: Condition::Always,
                    asked_from: AskedFrom::TheOpsOwnHandler,
                })
                .collect(),
            Shape::YesNo(refused),
        )
    }

    /// Every card the op names, whatever the answer was.
    #[cfg(test)]
    pub(crate) fn named(&self) -> &[Iid] {
        match self {
            Plan::NamesNoCard(_) => &[],
            Plan::Silent { named, .. } | Plan::Asks { named, .. } => named,
        }
    }

    /// The questions to ask, in the order the current code asks them.
    pub(crate) fn asks_list(&self) -> &[Ask] {
        match self {
            Plan::Asks { asks, .. } => asks,
            _ => &[],
        }
    }

    pub(crate) fn shape(&self) -> Option<Shape> {
        match self {
            Plan::Asks { shape, .. } => Some(*shape),
            Plan::NamesNoCard(_) | Plan::Silent { .. } => None,
        }
    }

    pub(crate) fn refused(&self) -> Option<Refused> {
        match self.shape() {
            Some(Shape::YesNo(report)) => Some(report),
            _ => None,
        }
    }
}

/// The classification. Exhaustive on purpose: no wildcard arm, so op #165 does not compile until
/// someone answers for it.
pub(crate) fn plan(op: &Op) -> Plan {
    match op {
        // sim/deletion.rs:591, inside `Sim::delete` — see [`AskedFrom::ASharedFunnel`]. That site
        // also reads the DELETION's cause-player rather than the op's controller, which only a
        // caller that knows the cause can supply; the dispatcher has the op's controller and no
        // way to know a battle from an effect.
        Op::Simultaneous(_) => Plan::silent(Vec::new(), Silence::CheckedByMembers),
        Op::SuspendForDigisorption { iid } => Plan::silent(vec![*iid], Silence::CheckedByMembers),
        Op::Delete { iid }
        | Op::DeleteWithFacts { iid, .. }
        | Op::DeleteBreedingDigimon { iid }
        | Op::TrashBreedingDigimon { iid } => Plan::asks(
            vec![*iid],
            vec![Ask {
                card: *iid,
                question: Question::CurrentEffect,
                condition: Condition::Always,
                asked_from: AskedFrom::ASharedFunnel,
            }],
            Shape::YesNo(Refused::NothingHappened),
        ),
        Op::MoveBreedingInstanceToBattle { iid } => Plan::current_effect(vec![*iid]),
        Op::MoveBattleInstanceToBreeding { iid }
        | Op::Suspend { iid }
        | Op::Unsuspend { iid }
        | Op::TrashOptionInBattle { iid } => Plan::asks(
            vec![*iid],
            vec![Ask {
                card: *iid,
                question: Question::CurrentEffect,
                condition: Condition::Always,
                asked_from: AskedFrom::TheOpsOwnHandler,
            }],
            Shape::YesNo(Refused::NothingHappened),
        ),
        Op::SkipNextUnsuspend { iid } => Plan::silent(vec![*iid], Silence::LandsDormantInstead),
        Op::SkipNextUnsuspendIfDpAtMost { iid, .. } => {
            Plan::silent(vec![*iid], Silence::LandsDormantInstead)
        }
        Op::SetNextUnsuspendPhaseLock {
            player,
            digimon_only,
            max_dp,
        } => Plan::no_cards(&[player, digimon_only, max_dp]),
        Op::AddTimedFieldRestriction {
            controller,
            restriction,
            side,
            recipient,
            duration,
        } => Plan::no_cards(&[controller, restriction, side, recipient, duration]),
        Op::GrantEffect { targets, .. } => {
            Plan::silent(targets.to_vec(), Silence::LandsDormantInstead)
        }
        Op::ModifyDp { iid, .. } => Plan::asks(
            vec![*iid],
            vec![
                Ask {
                    card: *iid,
                    question: Question::DpReduction,
                    condition: Condition::ReducesDpItHas,
                    asked_from: AskedFrom::TheOpsOwnHandler,
                },
                Ask {
                    card: *iid,
                    question: Question::CurrentEffect,
                    condition: Condition::ChangesDpItHas,
                    asked_from: AskedFrom::TheOpsOwnHandler,
                },
            ],
            Shape::StoreInactive,
        ),
        Op::ModifyPlayCost { iid, .. } => Plan::silent(vec![*iid], Silence::LandsDormantInstead),
        Op::GrantKeyword { targets, .. } => Plan::asks(
            targets.clone(),
            targets
                .iter()
                .map(|t| Ask {
                    card: *t,
                    question: Question::CurrentEffect,
                    condition: Condition::Always,
                    asked_from: AskedFrom::TheOpsOwnHandler,
                })
                .collect(),
            Shape::LogOnly,
        ),
        Op::AddColor { targets, .. } => {
            Plan::silent(targets.to_vec(), Silence::LandsDormantInstead)
        }
        Op::ReturnToHand { iid } => Plan::asks(
            vec![*iid],
            vec![
                Ask {
                    card: *iid,
                    question: Question::Return,
                    condition: Condition::Always,
                    asked_from: AskedFrom::TheOpsOwnHandler,
                },
                Ask {
                    card: *iid,
                    question: Question::CurrentEffect,
                    condition: Condition::Always,
                    asked_from: AskedFrom::TheOpsOwnHandler,
                },
            ],
            Shape::YesNo(Refused::NothingHappened),
        ),
        // sim/ops.rs:481/490. Both are whole-target questions, so both refuse with
        // `FailReason::Immune` and the checkpoint announces either one the same way. Which of the
        // two answers first is therefore no longer a difference the player can see.
        Op::ReturnToDeckBottom { iid, .. } => Plan::asks(
            vec![*iid],
            vec![
                Ask {
                    card: *iid,
                    question: Question::CurrentEffect,
                    condition: Condition::Always,
                    asked_from: AskedFrom::TheOpsOwnHandler,
                },
                Ask {
                    card: *iid,
                    question: Question::Return,
                    condition: Condition::Always,
                    asked_from: AskedFrom::TheOpsOwnHandler,
                },
            ],
            Shape::YesNo(Refused::NothingHappened),
        ),
        Op::DeDigivolve { iid, .. } => Plan::asks(
            vec![*iid],
            vec![
                Ask {
                    card: *iid,
                    question: Question::CurrentEffect,
                    condition: Condition::Always,
                    asked_from: AskedFrom::TheOpsOwnHandler,
                },
                Ask {
                    card: *iid,
                    question: Question::DeDigivolve,
                    condition: Condition::Always,
                    asked_from: AskedFrom::TheOpsOwnHandler,
                },
                Ask {
                    card: *iid,
                    question: Question::StackTrash {
                        pile: Pile::ActiveTop,
                        guard: GuardAnswer::DoesNotApply(WhyNoGuard::NotADigivolutionCardTrash),
                        redirect: RedirectAnswer::NotPolled(
                            WhyNoRedirect::NotADigivolutionCardTrash,
                        ),
                    },
                    condition: Condition::Always,
                    asked_from: AskedFrom::TheOpsOwnHandler,
                },
            ],
            Shape::YesNo(Refused::NoneOfTheCount {
                subject: CountSubject::Peeled { host: *iid },
            }),
        ),

        Op::SaveDigivolutionCardsUnderTamer { from, tamer, .. } => {
            Plan::current_effect(vec![*from, *tamer])
        }
        Op::PlaceUnderTamerFromHand { tamer, .. } => Plan::current_effect(vec![*tamer]),
        Op::PlaceUnderTamerFacedownFromHand { tamer, .. } => Plan::current_effect(vec![*tamer]),
        Op::PlaceUnderTamerFacedownFromDeckTop { tamer } => Plan::current_effect(vec![*tamer]),
        Op::MoveThisBattleCardUnderTamerFacedown { iid, tamer } => {
            Plan::current_effect(vec![*iid, *tamer])
        }
        Op::TrashUnderTamerFacedownBottom { tamer } => Plan::asks(
            vec![*tamer],
            vec![Ask {
                card: *tamer,
                question: Question::StackTrash {
                    pile: Pile::FaceDownUnderTamer,
                    guard: GuardAnswer::DoesNotApply(WhyNoGuard::FaceDownHasNoCardInformation),
                    redirect: RedirectAnswer::MustPoll(RedirectShape::Fixed(
                        TrashDigivolutionShape::Bottom(Declared::Fixed(1)),
                    )),
                },
                condition: Condition::Always,
                asked_from: AskedFrom::TheOpsOwnHandler,
            }],
            Shape::YesNo(Refused::NothingHappened),
        ),
        Op::TrashLinks { iid, .. } => Plan::silent(vec![*iid], Silence::LinkCardIsTheSubject),
        Op::TrashLinkAt { iid, .. } => Plan::silent(vec![*iid], Silence::LinkCardIsTheSubject),
        Op::PlaceSelectedLinkUnder { host, .. } => Plan::current_effect(vec![*host]),
        Op::PlaceLinkCardUnder { iid, .. } => Plan::current_effect(vec![*iid]),
        Op::TrashBottomDigivolution { iid, count } => Plan::asks(
            vec![*iid],
            vec![Ask {
                card: *iid,
                question: Question::StackTrash {
                    pile: Pile::FaceUpDigivolution,
                    guard: GuardAnswer::Consults(GuardShape::PositionalWindowFromBottom),
                    redirect: RedirectAnswer::MustPoll(RedirectShape::Fixed(
                        TrashDigivolutionShape::Bottom(*count),
                    )),
                },
                condition: Condition::Always,
                asked_from: AskedFrom::TheOpsOwnHandler,
            }],
            Shape::YesNo(Refused::NoneOfTheDigivolutionCards {
                host: *iid,
                declared: *count,
            }),
        ),
        Op::TrashChosenDigivolution { iid, count, .. } => Plan::asks(
            vec![*iid],
            vec![Ask {
                card: *iid,
                question: Question::StackTrash {
                    pile: Pile::FaceUpDigivolution,
                    guard: GuardAnswer::Consults(GuardShape::ChosenSetFilter),
                    redirect: RedirectAnswer::MustPoll(RedirectShape::Fixed(
                        TrashDigivolutionShape::Choose(*count),
                    )),
                },
                condition: Condition::Always,
                asked_from: AskedFrom::TheOpsOwnHandler,
            }],
            Shape::YesNo(Refused::NoneOfTheDigivolutionCards {
                host: *iid,
                declared: *count,
            }),
        ),
        Op::PlaceFacedownAsDigivolution { host, .. } => Plan::current_effect(vec![*host]),
        Op::TrashBottomFacedownDigivolution { iid } => Plan::asks(
            vec![*iid],
            vec![Ask {
                card: *iid,
                question: Question::StackTrash {
                    pile: Pile::FaceDownDigivolution,
                    guard: GuardAnswer::DoesNotApply(WhyNoGuard::FaceDownHasNoCardInformation),
                    redirect: RedirectAnswer::MustPoll(RedirectShape::Fixed(
                        TrashDigivolutionShape::Bottom(Declared::Fixed(1)),
                    )),
                },
                condition: Condition::Always,
                asked_from: AskedFrom::TheOpsOwnHandler,
            }],
            Shape::YesNo(Refused::NothingHappened),
        ),
        Op::PlayLinkCardAsDigimon { host, .. } => {
            Plan::silent(vec![*host], Silence::LinkCardIsTheSubject)
        }
        Op::Restrict { iid, .. } => Plan::asks(
            vec![*iid],
            vec![Ask {
                card: *iid,
                question: Question::CurrentEffect,
                condition: Condition::Always,
                asked_from: AskedFrom::TheOpsOwnHandler,
            }],
            Shape::LogOnly,
        ),
        Op::PlayUnderCardAsDigimon { card, .. } => Plan::current_effect(vec![card.host]),
        Op::PlayUnderCardAsTamer { card, .. } => Plan::current_effect(vec![card.host]),
        Op::RouteRevealed { routes, .. } => Plan::current_effect_members(
            routes
                .iter()
                .filter_map(|route| match route {
                    RevealRoute::Under { host, .. } => Some(*host),
                    _ => None,
                })
                .collect(),
        ),

        Op::PlaceThisSecurityCardUnder { host, .. } => Plan::current_effect(vec![*host]),
        Op::DnaDigivolve { sources, .. } => Plan::current_effect(sources.to_vec()),
        Op::DnaDigivolveFromTrash { sources, .. } => Plan::current_effect(sources.to_vec()),
        Op::FieldToSecurity { iid, .. } => Plan::asks(
            vec![*iid],
            vec![
                Ask {
                    card: *iid,
                    question: Question::Return,
                    condition: Condition::Always,
                    asked_from: AskedFrom::TheOpsOwnHandler,
                },
                Ask {
                    card: *iid,
                    question: Question::CurrentEffect,
                    condition: Condition::Always,
                    asked_from: AskedFrom::TheOpsOwnHandler,
                },
            ],
            Shape::YesNo(Refused::NothingHappened),
        ),
        Op::AllowAttackUnsuspended { iid, .. } => {
            Plan::silent(vec![*iid], Silence::LandsDormantInstead)
        }
        Op::PlaceThisOptionUnderDigimon { host } => Plan::current_effect(vec![*host]),
        Op::PlaceUnderAsDigivolution { source, host } => Plan::asks(
            vec![*source, *host],
            vec![
                Ask {
                    card: *source,
                    question: Question::CurrentEffect,
                    condition: Condition::Always,
                    asked_from: AskedFrom::TheOpsOwnHandler,
                },
                Ask {
                    card: *host,
                    question: Question::CurrentEffect,
                    condition: Condition::Always,
                    asked_from: AskedFrom::TheOpsOwnHandler,
                },
            ],
            Shape::YesNo(Refused::NothingHappened),
        ),
        Op::MindLink { tamer, host } => Plan::asks(
            vec![*tamer, *host],
            vec![
                Ask {
                    card: *tamer,
                    question: Question::CurrentEffect,
                    condition: Condition::Always,
                    asked_from: AskedFrom::TheOpsOwnHandler,
                },
                Ask {
                    card: *host,
                    question: Question::CurrentEffect,
                    condition: Condition::Always,
                    asked_from: AskedFrom::TheOpsOwnHandler,
                },
            ],
            Shape::YesNo(Refused::NothingHappened),
        ),
        Op::GrantImmunity { targets, .. } | Op::GrantImmunityDuring { targets, .. } => {
            Plan::silent(targets.clone(), Silence::LandsDormantInstead)
        }
        Op::GrantSuppressCheckedOptionSecurity { targets, .. } => {
            Plan::silent(targets.to_vec(), Silence::LandsDormantInstead)
        }
        Op::PlaceUnderOptionInBattle { card } => Plan::current_effect(vec![card.host]),
        Op::ForceAttack { attacker, .. } => {
            Plan::silent(vec![*attacker], Silence::AnAttackNotAnEffect)
        }
        Op::EndOfTurnAttack { attacker, .. } => {
            Plan::silent(vec![*attacker], Silence::AnAttackNotAnEffect)
        }
        Op::Blitz { attacker } | Op::OptionalDigimonAttack { attacker, .. } => {
            Plan::silent(vec![*attacker], Silence::AnAttackNotAnEffect)
        }
        // `target` is the opponent's Digimon (BT25-020, EX12-052).
        Op::BattleByEffect {
            attacker, target, ..
        } => Plan::silent(vec![*attacker, *target], Silence::ABattleNotAnEffect),
        Op::BlastDigivolve { target, .. } => Plan::current_effect(vec![*target]),
        Op::BlastDnaDigivolve { field_source, .. } => Plan::current_effect(vec![*field_source]),
        Op::TrashTopDigivolution { iid, count } => Plan::asks(
            vec![*iid],
            vec![Ask {
                card: *iid,
                question: Question::StackTrash {
                    pile: Pile::FaceUpDigivolution,
                    guard: GuardAnswer::Consults(GuardShape::PositionalWindowFromTop),
                    redirect: RedirectAnswer::MustPoll(RedirectShape::Fixed(
                        TrashDigivolutionShape::Top(*count),
                    )),
                },
                condition: Condition::Always,
                asked_from: AskedFrom::TheOpsOwnHandler,
            }],
            Shape::YesNo(Refused::NoneOfTheDigivolutionCards {
                host: *iid,
                declared: Declared::Fixed(*count),
            }),
        ),
        Op::TrashTopOfStack { iid } => Plan::asks(
            vec![*iid],
            vec![Ask {
                card: *iid,
                question: Question::StackTrash {
                    pile: Pile::ActiveTop,
                    guard: GuardAnswer::DoesNotApply(WhyNoGuard::NotADigivolutionCardTrash),
                    redirect: RedirectAnswer::NotPolled(WhyNoRedirect::NotADigivolutionCardTrash),
                },
                condition: Condition::Always,
                asked_from: AskedFrom::TheOpsOwnHandler,
            }],
            Shape::YesNo(Refused::NothingHappened),
        ),
        // §3-4-5: peeling an own top card does not move the field instance.
        Op::PlaceTopOfThisOnSecurityFacedown { iid } => Plan::current_effect(vec![*iid]),
        Op::TopCardToSecurity { iid } => Plan::current_effect(vec![*iid]),
        Op::PlaceOwnTopStackAsBottomDigivolution { iid } => Plan::current_effect(vec![*iid]),
        Op::TrashDigivolutionAt {
            iid,
            stack_indices,
            count,
        } => Plan::asks(
            vec![*iid],
            vec![Ask {
                card: *iid,
                question: Question::StackTrash {
                    pile: Pile::FaceUpDigivolution,
                    guard: GuardAnswer::Consults(GuardShape::NamedSetFilter),
                    redirect: RedirectAnswer::MustPoll(RedirectShape::ChooseWhatTheOpNamed),
                },
                condition: Condition::Always,
                asked_from: AskedFrom::TheOpsOwnHandler,
            }],
            Shape::YesNo(Refused::NoneOfTheDigivolutionCards {
                host: *iid,
                // The printing's own rule when it has one (an "up to N" cost); otherwise every named
                // position must go (Q2006).
                declared: count.unwrap_or(Declared::Fixed(
                    u8::try_from(stack_indices.len()).unwrap_or(u8::MAX),
                )),
            }),
        ),
        Op::DigivolveFromUnderTamer { target, card, .. } => {
            Plan::current_effect(vec![*target, card.host])
        }
        // Both carry an explicit `controller`, and the handler refuses before anything moves when
        // the target is not that player's instance.
        Op::EffectDigivolveFromHand { target, .. }
        | Op::EffectDigivolveFromTrash { target, .. } => Plan::current_effect(vec![*target]),
        Op::DigivolveFromSecurity { target, .. }
        | Op::DigivolveInspectedSecurity { target, .. } => Plan::current_effect(vec![*target]),
        Op::AppFusionByEffect {
            target, link_from, ..
        } => Plan::asks(
            vec![*target, *link_from],
            vec![Ask {
                card: *target,
                question: Question::CurrentEffect,
                condition: Condition::Always,
                asked_from: AskedFrom::TheOpsOwnHandler,
            }],
            Shape::YesNo(Refused::NothingHappened),
        ),
        Op::SpiritEvolveByEffect { target, .. } => Plan::current_effect(vec![*target]),
        Op::PlaceTrashCardsUnder { host, .. } | Op::PlaceRevealedUnder { host, .. } => {
            Plan::current_effect(vec![*host])
        }
        Op::PlaceHandCardUnderAsDigivolution { host, .. } => Plan::current_effect(vec![*host]),
        Op::LinkThisCard { target } => Plan::current_effect(vec![*target]),
        Op::LinkCard { host, .. } | Op::LinkCardWithPayment { host, .. } => {
            Plan::current_effect(vec![*host])
        }
        Op::DeleteAtEndOfTurn { iid, .. } => {
            Plan::silent(vec![*iid], Silence::AskedWhenTheQueueDrains)
        }
        Op::ScheduleFutureLeave { iid, .. } => {
            Plan::silent(vec![*iid], Silence::AskedWhenTheQueueDrains)
        }
        // §15-12-2: changing original DP is not a DP-minus effect.
        Op::SetBaseDp { iid, .. } => Plan::asks(
            vec![*iid],
            vec![Ask {
                card: *iid,
                question: Question::CurrentEffect,
                condition: Condition::ChangesDpItHas,
                asked_from: AskedFrom::TheOpsOwnHandler,
            }],
            Shape::StoreInactive,
        ),
        Op::TreatTamerAsDigimon { iid, .. } => Plan::asks(
            vec![*iid],
            vec![Ask {
                card: *iid,
                question: Question::CurrentEffect,
                condition: Condition::Always,
                asked_from: AskedFrom::TheOpsOwnHandler,
            }],
            Shape::LogOnly,
        ),
        Op::OverrideCardInfo { targets, .. } => Plan::asks(
            targets.clone(),
            targets
                .iter()
                .map(|t| Ask {
                    card: *t,
                    question: Question::CurrentEffect,
                    condition: Condition::Always,
                    asked_from: AskedFrom::TheOpsOwnHandler,
                })
                .collect(),
            Shape::StoreInactive,
        ),
        Op::ReturnDigiEggsToBottom { sources, .. } => Plan::silent(
            sources
                .iter()
                .filter_map(|source| match source {
                    DigiEggReturnSource::Digivolution { card } => Some(card.host),
                    DigiEggReturnSource::Trash(_) => None,
                })
                .collect(),
            Silence::CheckedByMembers,
        ),
        Op::ReturnDigivolutionCardToHand { card, .. } => {
            Plan::stack_return(card.host, Refused::NothingHappened)
        }

        Op::ReturnDigivolutionCardsToDeckBottom { host, .. } => Plan::stack_return(
            *host,
            Refused::NoneOfTheCount {
                subject: CountSubject::DigivolutionCards { host: *host },
            },
        ),

        Op::DigivolveRevealed { target, .. } => Plan::current_effect(vec![*target]),
        Op::ActivateEffectBox { target_iid, .. } => Plan::current_effect(vec![*target_iid]),
        Op::ActivateOwnSecurityEffectBox { iid } => Plan::current_effect(vec![*iid]),
        Op::GrantXrosWildcard { iid } => Plan::silent(vec![*iid], Silence::LandsDormantInstead),
        Op::GrantAllianceExtra { targets, .. } => {
            Plan::silent(targets.to_vec(), Silence::LandsDormantInstead)
        }
        Op::PlayUnderTamerCardAsDigimon { card } => Plan::current_effect(vec![card.host]),
        Op::PlaceUnderTamerStackCardUnderDigimon {
            card, dest_host, ..
        } => Plan::current_effect(vec![card.host, *dest_host]),
        Op::StagePlayUnderTamerCards { sources, .. } => {
            Plan::current_effect_members(sources.iter().map(|card| card.host).collect())
        }
        Op::StagePlayBattleCardUnder { source } => Plan::current_effect(vec![*source]),
        Op::PlaceTrashCardUnderTamer { tamer, .. } => Plan::current_effect(vec![*tamer]),
        Op::RevealEggDeckTopUnderHost { host } => Plan::current_effect(vec![*host]),
        Op::PlaceEggDeckTopAsTopDigivolution { host, .. } => Plan::current_effect(vec![*host]),
        Op::PlayUpToNNamedFromDigivolution { host, .. } => Plan::current_effect(vec![*host]),
        Op::MoveNamedDigivolutionCardToHostBottom {
            from_host, to_host, ..
        } => Plan::current_effect(vec![*from_host, *to_host]),
        Op::BlindPlaceOpponentHandCardUnder { host } => Plan::asks(
            vec![*host],
            vec![Ask {
                card: *host,
                question: Question::CurrentEffect,
                condition: Condition::Always,
                asked_from: AskedFrom::TheOpsOwnHandler,
            }],
            Shape::YesNo(Refused::NothingHappened),
        ),
        // Whole-Digimon return protection does not protect an individual stacked card.
        Op::MoveStackTop {
            iid, destination, ..
        } => match destination {
            StackTopDestination::Hand | StackTopDestination::Deck { .. } => {
                Plan::stack_return(*iid, Refused::NothingHappened)
            }
            StackTopDestination::Security { .. } => Plan::current_effect(vec![*iid]),
        },
        Op::SecurityTopToDeckBottom { player } => Plan::no_cards(&[player]),
        Op::ReturnTopOfStackToHand { iid } => Plan::stack_return(*iid, Refused::NothingHappened),
        Op::Draw { player, n } => Plan::no_cards(&[player, n]),
        Op::GainMemory { player, delta } => Plan::no_cards(&[player, delta]),
        Op::SetMemory { player, value } => Plan::no_cards(&[player, value]),
        Op::SwitchAttackTarget { target } => Plan::no_cards(&[target]),
        Op::EndTheAttack => Plan::no_cards(&[]),
        Op::TrashFromHand { player, indices } => Plan::no_cards(&[player, indices]),
        Op::ToSecurityFromDeck { player, n } => Plan::no_cards(&[player, n]),
        // No field target: the deck handler owns its opaque batch and immediate window.
        Op::TrashTopDeck { player, n } => Plan::no_cards(&[player, n]),
        Op::MoveToHand {
            player,
            zone,
            indices,
        } => Plan::no_cards(&[player, zone, indices]),
        Op::ModifySecurityDp {
            player,
            delta,
            duration,
        } => Plan::no_cards(&[player, delta, duration]),
        Op::PlayThisSecurityCard => Plan::no_cards(&[]),
        Op::PlaySecurityCardSelf { player, index } => Plan::no_cards(&[player, index]),
        Op::PlayThisSecurityCardEndOfBattle => Plan::no_cards(&[]),
        Op::DeleteThisSecurityCardAtEndOfTurn => Plan::no_cards(&[]),
        Op::ReturnThisSecurityCard => Plan::no_cards(&[]),
        Op::PlayCardFromZone {
            player,
            zone,
            index,
            payment,
            trigger_on_play,
            then_grant,
            enters_suspended,
        } => Plan::no_cards(&[
            player,
            zone,
            index,
            payment,
            trigger_on_play,
            then_grant,
            enters_suspended,
        ]),
        Op::BeginSecurityReveal { player } => Plan::no_cards(&[player]),
        Op::ReturnRevealedSecurity { card } => Plan::no_cards(&[card]),
        Op::BeginHandReveal { player, index } => Plan::no_cards(&[player, index]),
        Op::PlaceRevealedHandOnSecurity { card } => Plan::no_cards(&[card]),
        Op::BeginReveal { player, n } => Plan::no_cards(&[player, n]),
        Op::InspectSecurity { player } => Plan::no_cards(&[player]),
        Op::FinishSecurityInspection { batch } => Plan::no_cards(&[batch]),
        Op::AddInspectedSecurityToHand { batch, index } => Plan::no_cards(&[batch, index]),
        Op::ReturnRevealed {
            batch,
            to_top_offsets,
        } => Plan::no_cards(&[batch, to_top_offsets]),
        Op::ReturnRevealedOrdered {
            batch,
            to_top_offsets,
            to_bottom_offsets,
        } => Plan::no_cards(&[batch, to_top_offsets, to_bottom_offsets]),
        Op::TrashRevealed { batch } => Plan::no_cards(&[batch]),
        Op::AddRevealedToHand { batch, offsets } => Plan::no_cards(&[batch, offsets]),
        Op::TrashSelectedRevealed { batch, offsets } => Plan::no_cards(&[batch, offsets]),
        Op::PlayRevealedCard {
            batch,
            offset,
            trigger_on_play,
            enters_suspended,
        } => Plan::no_cards(&[batch, offset, trigger_on_play, enters_suspended]),
        Op::PlayRevealedCardWithPayment {
            batch,
            offset,
            payment,
            trigger_on_play,
            enters_suspended,
        } => Plan::no_cards(&[batch, offset, payment, trigger_on_play, enters_suspended]),
        Op::PlayInspectedSecurity {
            batch,
            index,
            trigger_on_play,
            enters_suspended,
        } => Plan::no_cards(&[batch, index, trigger_on_play, enters_suspended]),
        Op::PlaceRevealedOnSecurity { batch, offsets } => Plan::no_cards(&[batch, offsets]),
        Op::TrashSecurityTop { player, n } => Plan::no_cards(&[player, n]),
        Op::TrashThisSecurityCardAt { player, index } => Plan::no_cards(&[player, index]),
        Op::DnaDigivolveMixedZone {
            hand_index,
            sources,
        } => Plan::no_cards(&[hand_index, sources]),
        Op::ToSecurityFromTrash {
            player,
            index,
            top,
            face_up,
        } => Plan::no_cards(&[player, index, top, face_up]),
        Op::ShuffleSecurity { player } => Plan::no_cards(&[player]),
        Op::InspectOwnTop { zone, prompt } => Plan::no_cards(&[zone, prompt]),
        Op::RevealSecurityCard { player, index } => Plan::no_cards(&[player, index]),
        Op::RevealHandCard { player, index } => Plan::no_cards(&[player, index]),
        Op::SearchSecurityToHand {
            player,
            any_traits,
            card_type,
            prompt,
        } => Plan::no_cards(&[player, any_traits, card_type, prompt]),
        Op::FlipSecurityFaceUp { player } => Plan::no_cards(&[player]),
        Op::FlipSecurityFaceDown { player } => Plan::no_cards(&[player]),
        Op::PlaceThisOptionInBattle => Plan::no_cards(&[]),
        Op::AddNextDigivolveDiscount { delta } => Plan::no_cards(&[delta]),
        Op::ReturnHandToDeckTop { player, index } => Plan::no_cards(&[player, index]),

        Op::PlaceCardsOnDeckBottom { player, cards, .. } => Plan::no_cards(&[player, cards]),
        Op::PlaceOptionFromTrashInBattle { player, index } => Plan::no_cards(&[player, index]),
        Op::PlaceOptionFromHandInBattle { player, hand_index } => {
            Plan::no_cards(&[player, hand_index])
        }
        Op::UseOptionFree {
            player,
            source,
            payment,
            used_to_security,
            waive_color,
        } => Plan::no_cards(&[player, source, payment, used_to_security, waive_color]),
        Op::ActivateOptionSideMain { card } => Plan::no_cards(&[card]),
        Op::DigivolveThisSecurityCard => Plan::no_cards(&[]),
        Op::PlaceThisCardFaceUpOnSecurity => Plan::no_cards(&[]),
        Op::PlaceThisCardFaceUpOnSecurityBottom => Plan::no_cards(&[]),
        Op::PlaceThisCardFaceDownOnSecurity => Plan::no_cards(&[]),
        Op::PlaceThisCardFaceDownOnSecurityBottom => Plan::no_cards(&[]),
        Op::CreateToken {
            player,
            token,
            count,
        } => Plan::no_cards(&[player, token, count]),
        Op::GainMemoryAtEndOfTurn { player, delta } => Plan::no_cards(&[player, delta]),
        Op::ScheduleFuturePlay {
            card,
            from_zones,
            mandatory,
        } => Plan::no_cards(&[card, from_zones, mandatory]),
        Op::HatchDigiEgg { player } => Plan::no_cards(&[player]),
        Op::MoveBreedingToBattle { player } => Plan::no_cards(&[player]),
        Op::WinGame { player } => Plan::no_cards(&[player]),
        Op::PlayHandCardToBreeding {
            player,
            hand_index,
            payment,
        } => Plan::no_cards(&[player, hand_index, payment]),
        Op::PlayTrashCardToBreeding {
            player,
            trash_index,
            payment,
        } => Plan::no_cards(&[player, trash_index, payment]),
        Op::SetNextDigivolveDiscountConditional { player, cond } => Plan::no_cards(&[player, cond]),
        Op::SetNoBattleDeletionThisTurn => Plan::no_cards(&[]),
        Op::SetOpponentCantPlayDigimonByEffect { player } => Plan::no_cards(&[player]),
        Op::SetOpponentCantPlayDigimonUnderDpByEffect { player, dp } => {
            Plan::no_cards(&[player, dp])
        }
        Op::SetOpponentCantMoveDigimonUnderDpByEffect { player, dp } => {
            Plan::no_cards(&[player, dp])
        }
        Op::SetOpponentCantPlayTamerByEffect { player } => Plan::no_cards(&[player]),
        Op::SetOpponentCantActivateOnPlay { player } => Plan::no_cards(&[player]),
        Op::SetOpponentCantAddSecurityByEffect { player } => Plan::no_cards(&[player]),
        Op::SuppressOpponentSecurityEffects { player } => Plan::no_cards(&[player]),
        Op::SetNextDigisorptionWindow { window } => Plan::no_cards(&[window]),
        Op::AddTimedAura {
            suspended,
            recipient,
            controller,
            dp,
            keyword,
            requires_keyword,
            attack_unsuspended_scope,
            restriction,
            immunity,
            max_digivolution_cards,
            min_level,
            max_level,
            required_trait,
            effect,
            side,
            duration,
        } => Plan::no_cards(&[
            suspended,
            recipient,
            controller,
            dp,
            keyword,
            requires_keyword,
            attack_unsuspended_scope,
            restriction,
            immunity,
            max_digivolution_cards,
            min_level,
            max_level,
            required_trait,
            effect,
            side,
            duration,
        ]),
        Op::AddTimedPlayCostRestriction {
            controller,
            max_play_cost,
            restriction,
            side,
            duration,
        } => Plan::no_cards(&[controller, max_play_cost, restriction, side, duration]),
        Op::AddTimedDigimonAura {
            max_level,
            suspended,
            controller,
            dp,
            restriction,
            max_digivolution_cards,
            side,
            duration,
        } => Plan::no_cards(&[
            max_level,
            suspended,
            controller,
            dp,
            restriction,
            max_digivolution_cards,
            side,
            duration,
        ]),
        Op::AddTimedPlayCost {
            controller,
            delta,
            side,
            duration,
        } => Plan::no_cards(&[controller, delta, side, duration]),
        Op::LockOpponentOption { player, duration } => Plan::no_cards(&[player, duration]),
        Op::ActivateSecurityEffectBox {
            invocation,
            player,
            sec_index,
            when,
        } => Plan::no_cards(&[invocation, player, sec_index, when]),
        Op::RevealAllSecurityChoose { player, .. } => Plan::no_cards(&[player]),
        Op::DigiXrosFromTrash {
            player,
            trash_idx,
            materials,
        } => Plan::no_cards(&[player, trash_idx, materials]),
        Op::StagePlayTrashCardsUnder { player, indices } => Plan::no_cards(&[player, indices]),
        Op::StagePlaySecurityCardsUnder {
            player, indices, ..
        } => Plan::no_cards(&[player, indices]),
        Op::BlindReturnOpponentHandToDeckBottom { chooser, keep } => {
            Plan::no_cards(&[chooser, keep])
        }
        Op::PlaceHandCardOnSecurityTopFacedown {
            player,
            index,
            bottom,
            face_up,
        } => Plan::no_cards(&[player, index, bottom, face_up]),
        Op::SetOpponentCost10PlusCantAttackPlayers { player, until } => {
            Plan::no_cards(&[player, until])
        }
        Op::SetOpponentCantSuspendExceptHighestCost { player, until } => {
            Plan::no_cards(&[player, until])
        }
        Op::SetOpponentCantPlayFromTrashByEffect { player } => Plan::no_cards(&[player]),
    }
}

// -------------------------------------------------------------------------------------------
// The second and third questions: the per-card guard, and the redirect.
// -------------------------------------------------------------------------------------------

/// Which cards an op takes off a Digimon's stack, by face.
///
/// The distinction between the faces rests on a RULE, not on the data layout. §4-7-9/10: a
/// face-down card under another "is treated as having no card information (can't be referenced)".
/// The per-card guard is a §2-3-1-2 NAME criterion (`UnderCardGuard::NameIs`), and a card with no
/// referenceable information matches no name — so the guard cannot reach a face-down slot, and
/// an op that trashes from it is right not to ask. §4-8-1 supplies the other half: a face-down card
/// has not stopped being a digivolution card, so "trash a digivolution card" still reaches it
/// (Q4785 directs exactly that).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Pile {
    /// The face-up slots below the active top — the §4-3-2 digivolution cards a name can match.
    FaceUpDigivolution,
    /// The face-down slots — no scan that resolves a card id reaches one (§4-7-9/10), which is
    /// also why a face-down [X Antibody] neither grants its own guard nor is protected by
    /// another copy's.
    FaceDownDigivolution,
    /// Q2227: stored cards become digivolution cards while their Tamer is also a Digimon.
    FaceDownUnderTamer,
    /// The active top card itself (`stack.last()`), which is not a digivolution card at all.
    /// Q4563 separates the two in one answer: ＜De-Digivolve＞ takes what is stacked ABOVE, a
    /// digivolution-card trash takes what is stacked BELOW.
    ActiveTop,
}

/// Why an op that takes cards off a stack does not consult the per-card guard.
///
/// Each variant is a rule, quotable. This is the "thought about it and decided no" half — the
/// blank ([`PileWork::TouchesNoPile`]) is the other half, and the two must not be confusable.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum WhyNoGuard {
    /// §4-7-9/10 — the pile is face down, so its cards have no card information to match a name
    /// criterion against. Settled 2026-08-21; a later reader should not reopen it.
    FaceDownHasNoCardInformation,
    /// Q4563 / §16-12 — the op removes the card stacked ABOVE, which the rules do not count as
    /// trashing digivolution cards, so the guard's clause ("[X] in this Digimon's digivolution
    /// cards") has no subject on this path.
    NotADigivolutionCardTrash,
}

/// What a guarded card does to the trash, when the guard is consulted. Q1922 fixes positions: a
/// guarded card is passed over, never substituted by the next card along.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum GuardShape {
    /// A positional printing counting up from the bottom: the window is the bottom `count`
    /// digivolution positions, and examining a guarded one still spends one of the `count`.
    PositionalWindowFromBottom,
    /// The same, counting down from the card directly below the active top.
    PositionalWindowFromTop,
    /// A 「選んで」 printing declares over the WHOLE pile — a guarded card is still a candidate
    /// (Q1923) and still spends none of the N (Q1920: a ＜Digi-Burst＞ trash is an effect's trash,
    /// so it cannot pay). The player picks inside the handler, after this stage, so all this
    /// shape can hand over is which of the picked cards may actually be taken.
    ChosenSetFilter,
    /// The op arrives with the positions already chosen, so the guard filters that set.
    NamedSetFilter,
}

/// Whether the op consults the per-card guard, and if not, which rule says so.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum GuardAnswer {
    Consults(GuardShape),
    DoesNotApply(WhyNoGuard),
}

/// Why an op that takes cards off a stack does not open the redirect window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum WhyNoRedirect {
    /// Q4563 — BT10-084 replaces an effect that would trash **digivolution cards**, and a peel of
    /// the active top is not one. A rule, not an omission.
    NotADigivolutionCardTrash,
}

/// The shape handed to `Sim::poll_would_trash_digivolution`, which the responder reproduces on its
/// own stack.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RedirectShape {
    /// The op's own payload fixes it.
    Fixed(TrashDigivolutionShape),
    /// `Op::TrashDigivolutionAt` arrives with its positions already chosen, so its count is the
    /// size of the set the OP NAMED — a payload read rather than a printed N, which is why it is
    /// not a `Fixed` shape. Q1922/Q2004/Q2005: what the guard would leave is no part of it.
    ChooseWhatTheOpNamed,
}

/// Whether the op opens the redirect window, and if not, which rule says so.
///
/// [`Self::MustPoll`] is an INSTRUCTION, never an answer: the poll asks a player, so what it
/// returns is not something a classification can hold. See [`PileWork::pauses`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RedirectAnswer {
    MustPoll(RedirectShape),
    NotPolled(WhyNoRedirect),
}

/// What `Sim::apply_op` would have to settle about a Digimon's stacked cards before running `op` —
/// the second and third questions, for the ops whose subject is "an effect trashing this Digimon's
/// stacked cards".
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PileWork {
    /// No stack-trash question exists in the operation's protection plan.
    TouchesNoPile,
    /// The op trashes cards off `host`'s stack, and here is the pile plus both answers.
    Trashes {
        host: Iid,
        pile: Pile,
        guard: GuardAnswer,
        redirect: RedirectAnswer,
    },
}

impl PileWork {
    /// Whether settling this plan requires asking a player.
    ///
    /// `Sim::poll_would_trash_digivolution` returns `Result<Option<usize>, NeedDecision>`: it may
    /// suspend mid-question and be re-run once an answer exists. Anything built on these plans has
    /// to be able to carry that — a checkpoint returning a plain value could not run the redirect
    /// at all, and would silently drop BT10-084.
    #[cfg(test)]
    pub(crate) fn pauses(&self) -> bool {
        matches!(
            self,
            PileWork::Trashes {
                redirect: RedirectAnswer::MustPoll(_),
                ..
            }
        )
    }
}

/// The result type anything consuming a [`PileWork`] must return: settling one can require asking
/// a player (`Sim::poll_would_trash_digivolution` may suspend mid-question), so a plain value could
/// not carry the redirect at all. Declared rather than described so the constraint is checkable by
/// the compiler the moment the checkpoint is written.
pub(crate) type Settled<T> = Result<T, NeedDecision>;

/// The stack question owns its pile, guard and replacement semantics.
pub(crate) fn pile_work(op: &Op) -> PileWork {
    plan(op)
        .asks_list()
        .iter()
        .find_map(|ask| match ask.question {
            Question::StackTrash {
                pile,
                guard,
                redirect,
            } => Some(PileWork::Trashes {
                host: ask.card,
                pile,
                guard,
                redirect,
            }),
            _ => None,
        })
        .unwrap_or(PileWork::TouchesNoPile)
}

/// `op` with `protected` taken out of the cards it names — what a [`Shape::WhichCards`] answer
/// turns the op into, so the checkpoint can hand the handler an action to perform rather than a
/// verdict to interpret.
///
/// Only an op that carries a LIST of targets has anything to take out; the ops classified
/// `WhichCards` are exactly those, and are exactly the ones with an arm here. A `WhichCards` op
/// that fell through to the clone would silently keep touching a protected card, which is why
/// `an_op_whose_answer_picks_cards_is_really_narrowed_by_it` walks the classification and checks
/// each one loses the card.
pub(crate) fn narrowed(op: &Op, protected: &[Iid]) -> Op {
    match op {
        Op::RouteRevealed {
            batch,
            routes,
            rest,
        } => Op::RouteRevealed {
            batch: *batch,
            rest: *rest,
            routes: routes
                .iter()
                .filter(|route| {
                    !matches!(route,
                RevealRoute::Under { host, .. } if protected.contains(host))
                })
                .cloned()
                .collect(),
        },
        Op::StagePlayUnderTamerCards {
            player,
            sources,
            order,
        } => Op::StagePlayUnderTamerCards {
            player: *player,
            order: *order,
            sources: sources
                .iter()
                .filter(|card| !protected.contains(&card.host))
                .copied()
                .collect(),
        },
        other => other.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{BattleComparison, PlacementOrder};

    /// The register, pinned. Every one of these is a call site read out of `sim/` by hand; if the
    /// classification and the engine ever disagree, this is where it shows.
    #[test]
    fn the_classification_matches_the_register() {
        let yes = |card: Iid, question: Question| Ask {
            card,
            question,
            condition: Condition::Always,

            asked_from: AskedFrom::TheOpsOwnHandler,
        };

        // sim/ops.rs:338 — one question, one card.
        assert_eq!(
            plan(&crate::OpData::Suspend { iid: 7 }).asks_list(),
            [yes(7, Question::CurrentEffect)]
        );
        // sim/ops.rs:425/426 — two questions, `||`-joined into one gate.
        assert_eq!(
            plan(&crate::OpData::ReturnToHand { iid: 7 }).asks_list(),
            [yes(7, Question::Return), yes(7, Question::CurrentEffect)]
        );
        // sim/ops.rs:528/529/530 — the match guard asks three.
        assert_eq!(
            plan(&crate::OpData::DeDigivolve { iid: 7, max: 2 }).asks_list(),
            [
                yes(7, Question::CurrentEffect),
                yes(7, Question::DeDigivolve),
                yes(
                    7,
                    Question::StackTrash {
                        pile: Pile::ActiveTop,
                        guard: GuardAnswer::DoesNotApply(WhyNoGuard::NotADigivolutionCardTrash),
                        redirect: RedirectAnswer::NotPolled(
                            WhyNoRedirect::NotADigivolutionCardTrash
                        )
                    }
                ),
            ]
        );
        // sim/under_cards.rs:91/95 — one op, two DIFFERENT cards.
        assert_eq!(
            plan(&crate::OpData::PlaceUnderAsDigivolution { source: 4, host: 9 }).asks_list(),
            [
                yes(4, Question::CurrentEffect),
                yes(9, Question::CurrentEffect)
            ]
        );
        // sim/buffs.rs:102 — the sign is the payload's, "is there DP to reduce" the board's.
        assert_eq!(
            plan(&crate::OpData::ModifyDp {
                iid: 7,
                delta: -3000,
                duration: crate::DurationData::ThisTurn,
            })
            .asks_list(),
            [
                Ask {
                    card: 7,
                    question: Question::DpReduction,
                    condition: Condition::ReducesDpItHas,

                    asked_from: AskedFrom::TheOpsOwnHandler,
                },
                Ask {
                    card: 7,
                    question: Question::CurrentEffect,
                    condition: Condition::ChangesDpItHas,

                    asked_from: AskedFrom::TheOpsOwnHandler,
                }
            ]
        );
        // §15-12-2: only general effect immunity suppresses information changes.
        assert_eq!(
            plan(&crate::OpData::SetBaseDp {
                iid: 7,
                value: 1000,
                duration: crate::DurationData::ThisTurn,
            })
            .asks_list(),
            [Ask {
                card: 7,
                question: Question::CurrentEffect,
                condition: Condition::ChangesDpItHas,

                asked_from: AskedFrom::TheOpsOwnHandler,
            }]
        );
        // sim/buffs.rs:193 — the buff lands either way; only the log line is gated.
        assert_eq!(
            plan(&crate::OpData::GrantKeyword {
                targets: vec![3, 5],
                keyword: crate::Kw::Rush,
                duration: crate::DurationData::ThisTurn,
            })
            .asks_list(),
            [
                Ask {
                    card: 3,
                    question: Question::CurrentEffect,
                    condition: Condition::Always,

                    asked_from: AskedFrom::TheOpsOwnHandler,
                },
                Ask {
                    card: 5,
                    question: Question::CurrentEffect,
                    condition: Condition::Always,

                    asked_from: AskedFrom::TheOpsOwnHandler,
                },
            ]
        );
        assert!(
            plan(&crate::OpData::GrantImmunity {
                targets: vec![3, 5],
                immunity: crate::Immunity::OpponentDigimonEffects,
                duration: crate::DurationData::ThisTurn,
            })
            .asks_list()
            .is_empty()
        );

        // All seven stacked-card handlers ask the same question about the whole target.
        for (op, label) in [
            (
                crate::OpData::TrashBottomDigivolution {
                    iid: 7,
                    count: Declared::Fixed(2),
                },
                "bottom",
            ),
            (
                crate::OpData::TrashChosenDigivolution {
                    iid: 7,
                    count: Declared::Fixed(2),
                    digiburst: false,
                    selected: None,
                },
                "chosen",
            ),
            (
                crate::OpData::TrashBottomFacedownDigivolution { iid: 7 },
                "facedown",
            ),
            (
                crate::OpData::TrashTopDigivolution { iid: 7, count: 2 },
                "top",
            ),
            (crate::OpData::TrashTopOfStack { iid: 7 }, "top-of-stack"),
            (
                crate::OpData::TrashDigivolutionAt {
                    iid: 7,
                    stack_indices: vec![0]
                        .into_iter()
                        .map(|position| crate::SelectedUnderCardData::test_selected(7, position))
                        .collect(),
                    count: None,
                },
                "at-index",
            ),
        ] {
            assert_eq!(
                plan(&op).asks_list(),
                [yes(
                    7,
                    match pile_work(&op) {
                        PileWork::Trashes {
                            pile,
                            guard,
                            redirect,
                            ..
                        } => Question::StackTrash {
                            pile,
                            guard,
                            redirect
                        },
                        PileWork::TouchesNoPile => panic!("stack operation must declare its pile"),
                    }
                )],
                "{label} handler"
            );
        }
        // The seventh is `Op::DeDigivolve`, asserted above alongside its two siblings.
    }

    /// The one entry that is not like the other twenty-one: a question the checkpoint must NOT
    /// take. It is invisible in a shape or a question — it is the difference between asking in one
    /// place and asking in two — so it is pinned on its own.
    #[test]
    fn the_one_call_site_that_is_not_like_the_others() {
        // sim/deletion.rs — `Sim::delete`'s question, and `Op::Delete` is one caller of fifteen.
        // Hoisting it would ask for the op and leave the other fourteen asking inside `delete`,
        // which is two places rather than one.
        assert_eq!(
            plan(&crate::OpData::Delete { iid: 7 })
                .asks_list()
                .iter()
                .map(|a| (a.question, a.asked_from, a.settled_at_the_checkpoint()))
                .collect::<Vec<_>>(),
            [(Question::CurrentEffect, AskedFrom::ASharedFunnel, false)]
        );
    }

    /// Every op the classification lists as asking, as a value. Pinned to the source scan in
    /// Cases for the payload and target behavior checks; an op that starts asking without
    /// joining this list makes that assertion red rather than being read by nothing.
    fn every_asking_op() -> Vec<Op> {
        let turn = crate::DurationData::ThisTurn;
        vec![
            crate::OpData::DeleteBreedingDigimon { iid: 7 },
            crate::OpData::TrashBreedingDigimon { iid: 7 },
            crate::OpData::Delete { iid: 7 },
            crate::OpData::DeleteWithFacts {
                iid: 7,
                read: crate::DeletedFactKind::PlayCost,
            },
            crate::OpData::Suspend { iid: 7 },
            crate::OpData::Unsuspend { iid: 7 },
            crate::OpData::TrashUnderTamerFacedownBottom { tamer: 7 },
            crate::OpData::TrashOptionInBattle { iid: 7 },
            crate::OpData::ReturnDigivolutionCardsToDeckBottom {
                order: PlacementOrder::Choose,
                host: 7,
                cards: crate::UnderCardSetData::Chosen(
                    vec![0]
                        .into_iter()
                        .map(|position| crate::SelectedUnderCardData::test_selected(7, position))
                        .collect(),
                ),
            },
            crate::OpData::ModifyDp {
                iid: 7,
                delta: -3000,
                duration: turn,
            },
            crate::OpData::GrantKeyword {
                targets: vec![7],
                keyword: crate::Kw::Rush,
                duration: turn,
            },
            crate::OpData::ReturnToHand { iid: 7 },
            crate::OpData::ReturnToDeckBottom { iid: 7, top: false },
            crate::OpData::DeDigivolve { iid: 7, max: 2 },
            crate::OpData::TrashBottomDigivolution {
                iid: 7,
                count: Declared::Fixed(2),
            },
            crate::OpData::TrashChosenDigivolution {
                iid: 7,
                count: Declared::Fixed(2),
                digiburst: false,
                selected: None,
            },
            crate::OpData::TrashBottomFacedownDigivolution { iid: 7 },
            crate::OpData::Restrict {
                iid: 7,
                restriction: crate::Restriction::Attack,
                duration: turn,
            },
            crate::OpData::FieldToSecurity {
                iid: 7,
                top: true,
                face_up: false,
            },
            crate::OpData::PlaceUnderAsDigivolution { source: 4, host: 9 },
            crate::OpData::MindLink { tamer: 4, host: 9 },
            crate::OpData::RouteRevealed {
                batch: crate::RevealBatch::new(1),
                routes: vec![crate::RevealRouteData::Under {
                    host: 7,
                    offsets: vec![crate::DeckOffset(0)],
                    face_down: false,
                    tamer_only: false,
                }],
                rest: crate::RevealRemainder::Trash,
            },
            crate::OpData::StagePlayUnderTamerCards {
                player: 0,
                sources: vec![crate::SelectedUnderCardData::test_selected(7, 0)],
                order: PlacementOrder::Selected,
            },
            crate::OpData::TrashTopDigivolution { iid: 7, count: 2 },
            crate::OpData::TrashTopOfStack { iid: 7 },
            crate::OpData::TrashDigivolutionAt {
                iid: 7,
                stack_indices: vec![0]
                    .into_iter()
                    .map(|position| crate::SelectedUnderCardData::test_selected(7, position))
                    .collect(),
                count: None,
            },
            crate::OpData::SetBaseDp {
                iid: 7,
                value: 1000,
                duration: turn,
            },
            crate::OpData::TreatTamerAsDigimon {
                iid: 7,
                dp: 3000,
                duration: turn,
            },
            crate::OpData::OverrideCardInfo {
                targets: vec![7],
                name: None,
                colors: vec![],
                base_dp: None,
                duration: turn,
            },
            crate::OpData::BlindPlaceOpponentHandCardUnder { host: 9 },
        ]
    }

    /// A [`Condition`] other than `Always` names the payload it reads, and `Sim::condition_holds`
    /// reads it by matching the op. Attaching one to an op that has no such payload leaves that
    /// match with nothing to read, and its catch-all answers "not asked" — so the protection would
    /// go unasked rather than fail loudly. This is the pairing that keeps that arm unreachable.
    #[test]
    fn a_conditional_question_is_asked_only_about_the_op_whose_payload_it_reads() {
        let mut conditional = 0usize;
        for op in every_asking_op() {
            for ask in plan(&op).asks_list() {
                let pairs = match ask.condition {
                    Condition::Always => continue,
                    Condition::ReducesDpItHas => matches!(op, crate::OpData::ModifyDp { .. }),
                    Condition::ChangesDpItHas => {
                        matches!(
                            op,
                            crate::OpData::ModifyDp { .. } | crate::OpData::SetBaseDp { .. }
                        )
                    }
                };
                assert!(
                    pairs,
                    "{op:?} carries {:?}, whose payload it does not have",
                    ask.condition
                );
                conditional += 1;
            }
        }
        // Anti-vacuity: flattening both to `Always` would satisfy the loop by never entering it.
        assert_eq!(
            conditional, 3,
            "DP changes check existence; reduction protection also checks the direction"
        );
    }

    /// A `WhichCards` answer is carried out by REWRITING the op, so an op classified that way has
    /// to really lose the card. A `narrowed` that fell through to its clone arm would hand the
    /// handler the unchanged action and the protection would do nothing at all — silently.
    #[test]
    fn an_op_whose_answer_picks_cards_is_really_narrowed_by_it() {
        let mut picking = 0usize;
        for op in every_asking_op() {
            if plan(&op).shape() != Some(Shape::WhichCards) {
                continue;
            }
            picking += 1;
            let Some(&card) = plan(&op).named().first() else {
                panic!("{op:?} answers `Shape::WhichCards` yet names no card");
            };
            assert!(
                !plan(&narrowed(&op, &[card])).named().contains(&card),
                "{op:?}: `narrowed` left {card} in the op, so a protected card would still be touched"
            );
            assert!(
                plan(&narrowed(&op, &[])).named().contains(&card),
                "{op:?}: `narrowed` dropped {card} without being asked to"
            );
        }
        assert_eq!(
            picking, 2,
            "revealed routes and under-card play narrow their protected members"
        );
    }

    /// The four ops whose caller reads a COUNT rather than a boolean say so, and say it with their
    /// own payload's number. `crate::OpReportData::Failed` carries no count at all, so borrowing it here would
    /// make a "by trashing N" cost (Q2006) unanswerable.
    #[test]
    fn the_ops_whose_caller_counts_cards_report_a_count() {
        assert_eq!(
            plan(&crate::OpData::TrashBottomDigivolution {
                iid: 7,
                count: Declared::Fixed(3)
            })
            .refused(),
            Some(Refused::NoneOfTheDigivolutionCards {
                host: 7,
                declared: Declared::Fixed(3),
            })
        );
        assert_eq!(
            plan(&crate::OpData::TrashDigivolutionAt {
                iid: 7,
                stack_indices: vec![0, 2]
                    .into_iter()
                    .map(|position| crate::SelectedUnderCardData::test_selected(7, position))
                    .collect(),
                count: None,
            })
            .refused(),
            Some(Refused::NoneOfTheDigivolutionCards {
                host: 7,
                declared: Declared::Fixed(2),
            })
        );
        // ＜De-Digivolve＞ counts a PEEL, which is not a digivolution-card trash (Q4563): a
        // blocked one owes its reader that count as zero, under its own subject, so a "did this
        // effect trash digivolution cards" reader never sees it either way.
        assert_eq!(
            plan(&crate::OpData::DeDigivolve { iid: 7, max: 2 }).refused(),
            Some(Refused::NoneOfTheCount {
                subject: CountSubject::Peeled { host: 7 },
            })
        );
    }

    /// An op that names no card answers with the blank, and that is the only place the blank is
    /// allowed. Without this the previous test could be satisfied by a classification that never
    /// returns `NamesNoCard` at all.
    #[test]
    fn an_op_that_names_no_card_answers_with_the_blank() {
        assert_eq!(plan(&crate::OpData::EndTheAttack), Plan::no_cards(&[]));
        assert_eq!(
            plan(&crate::OpData::Draw { player: 0, n: 1 }),
            Plan::no_cards(&[])
        );
    }

    /// An op that names a card and asks nothing still has to say which cards it named — that is
    /// the difference between an answer and a blank.
    #[test]
    fn a_silent_op_still_names_its_cards() {
        assert_eq!(
            plan(&crate::OpData::BattleByEffect {
                attacker: 11,
                target: 12,
                comparison: BattleComparison::Rules
            }),
            Plan::Silent {
                named: vec![11, 12],
                why: Silence::ABattleNotAnEffect,
            }
        );
        assert_eq!(
            plan(&crate::OpData::AddColor {
                targets: vec![2, 4],
                colors: vec![],
                duration: crate::DurationData::ThisTurn,
            }),
            Plan::Silent {
                named: vec![2, 4],
                why: Silence::LandsDormantInstead,
            }
        );
    }

    /// One op per reason, so every `Silence` variant is held by an op it really describes.
    #[test]
    fn each_silence_reason_is_held_by_an_op_it_describes() {
        let why = |op: &Op| match plan(op) {
            Plan::Silent { why, .. } => Some(why),
            _ => None,
        };
        // sim/attack.rs — the attacker's own declaration.
        assert_eq!(
            why(&crate::OpData::EndOfTurnAttack {
                attacker: 7,
                suspend: true,
            }),
            Some(Silence::AnAttackNotAnEffect)
        );
        assert_eq!(
            why(&crate::OpData::BattleByEffect {
                attacker: 7,
                target: 9,
                comparison: BattleComparison::Rules
            }),
            Some(Silence::ABattleNotAnEffect)
        );
        // Pending processing asks with the scheduling effect's provenance.
        assert_eq!(
            why(&crate::OpData::DeleteAtEndOfTurn {
                iid: 7,
                duration: crate::EndOfTurnDuration::ThisTurn
            }),
            Some(Silence::AskedWhenTheQueueDrains)
        );
    }

    /// The register for the second and third questions, pinned: thirteen per-card-guard call sites
    /// and four redirect call sites, read out of `sim/` by hand. The second independent line of
    /// defence, exactly as `the_classification_matches_the_register` is for the first.
    #[test]
    fn the_pile_classification_matches_the_register() {
        // sim/under_cards.rs — guard at :1689 (collect) / :1700 (all-guarded window, pre-poll) /
        // :1726 (skip in place during removal); redirect at :1707.
        assert_eq!(
            pile_work(&crate::OpData::TrashBottomDigivolution {
                iid: 7,
                count: Declared::Fixed(2)
            }),
            PileWork::Trashes {
                host: 7,
                pile: Pile::FaceUpDigivolution,
                guard: GuardAnswer::Consults(GuardShape::PositionalWindowFromBottom),
                redirect: RedirectAnswer::MustPoll(RedirectShape::Fixed(
                    TrashDigivolutionShape::Bottom(Declared::Fixed(2))
                )),
            }
        );
        // sim/under_cards.rs — guard at :2057 / :2068 / :2094; redirect at :2075.
        assert_eq!(
            pile_work(&crate::OpData::TrashTopDigivolution { iid: 7, count: 2 }),
            PileWork::Trashes {
                host: 7,
                pile: Pile::FaceUpDigivolution,
                guard: GuardAnswer::Consults(GuardShape::PositionalWindowFromTop),
                redirect: RedirectAnswer::MustPoll(RedirectShape::Fixed(
                    TrashDigivolutionShape::Top(2)
                )),
            }
        );
        // sim/under_cards.rs — the handler offers every digivolution card and drops the guarded
        // ones when it takes them; the checkpoint reads the guard for the redirect stage (a pause,
        // so the positions are re-read after it) and hands the survivors on.
        assert_eq!(
            pile_work(&crate::OpData::TrashChosenDigivolution {
                iid: 7,
                count: Declared::Fixed(2),
                digiburst: false,
                selected: None,
            }),
            PileWork::Trashes {
                host: 7,
                pile: Pile::FaceUpDigivolution,
                guard: GuardAnswer::Consults(GuardShape::ChosenSetFilter),
                redirect: RedirectAnswer::MustPoll(RedirectShape::Fixed(
                    TrashDigivolutionShape::Choose(Declared::Fixed(2))
                )),
            }
        );
        // sim/under_cards.rs — guard at :2250 / :2266 (drop guarded positions from the chosen set,
        // pre-poll) / :2297 (re-drop at removal time); redirect at :2281, whose count is the size
        // of the payload's OWN named set — hence `ChooseWhatTheOpNamed`, not a fixed shape.
        assert_eq!(
            pile_work(&crate::OpData::TrashDigivolutionAt {
                iid: 7,
                stack_indices: vec![0, 1]
                    .into_iter()
                    .map(|position| crate::SelectedUnderCardData::test_selected(7, position))
                    .collect(),
                count: None,
            }),
            PileWork::Trashes {
                host: 7,
                pile: Pile::FaceUpDigivolution,
                guard: GuardAnswer::Consults(GuardShape::NamedSetFilter),
                redirect: RedirectAnswer::MustPoll(RedirectShape::ChooseWhatTheOpNamed),
            }
        );
        // sim/under_cards.rs:1993 — no guard call site (§4-7-9/10 says there is nothing for a name
        // criterion to match), and a redirect polled with the plain positional shape: the ruling
        // that put it there also said face state is not a shape constraint, so `Bottom(1)` is the
        // assertion that would fail if a "face-down" shape were ever invented for it.
        assert_eq!(
            pile_work(&crate::OpData::TrashBottomFacedownDigivolution { iid: 7 }),
            PileWork::Trashes {
                host: 7,
                pile: Pile::FaceDownDigivolution,
                guard: GuardAnswer::DoesNotApply(WhyNoGuard::FaceDownHasNoCardInformation),
                redirect: RedirectAnswer::MustPoll(RedirectShape::Fixed(
                    TrashDigivolutionShape::Bottom(Declared::Fixed(1))
                )),
            }
        );
        // sim/under_cards.rs:2138 and sim/ops.rs:528-530 — both take the card stacked ABOVE, which
        // Q4563 puts outside "trashing digivolution cards" in the same answer that puts the cards
        // below inside it.
        for (op, label) in [
            (crate::OpData::TrashTopOfStack { iid: 7 }, "top-of-stack"),
            (
                crate::OpData::DeDigivolve { iid: 7, max: 2 },
                "de-digivolve",
            ),
        ] {
            assert_eq!(
                pile_work(&op),
                PileWork::Trashes {
                    host: 7,
                    pile: Pile::ActiveTop,
                    guard: GuardAnswer::DoesNotApply(WhyNoGuard::NotADigivolutionCardTrash),
                    redirect: RedirectAnswer::NotPolled(WhyNoRedirect::NotADigivolutionCardTrash),
                },
                "{label} handler"
            );
        }
    }

    /// An op that trashes nothing off a stack answers the blank, and that is the only place the
    /// blank is allowed. Without this the structural check could be satisfied by a classification
    /// that never returns `TouchesNoPile` at all.
    #[test]
    fn an_op_that_trashes_no_stacked_cards_answers_the_blank() {
        assert_eq!(
            pile_work(&crate::OpData::EndTheAttack),
            PileWork::TouchesNoPile
        );
        assert_eq!(
            pile_work(&crate::OpData::Delete { iid: 7 }),
            PileWork::TouchesNoPile
        );
        assert_eq!(
            pile_work(&crate::OpData::TrashLinkAt { iid: 7, index: 0 }),
            PileWork::TouchesNoPile
        );
        // Q2227/§4-8-1: the checkpoint asks whether this Tamer is also a Digimon.
        assert_eq!(
            pile_work(&crate::OpData::TrashUnderTamerFacedownBottom { tamer: 7 }),
            PileWork::Trashes {
                host: 7,
                pile: Pile::FaceDownUnderTamer,
                guard: GuardAnswer::DoesNotApply(WhyNoGuard::FaceDownHasNoCardInformation),
                redirect: RedirectAnswer::MustPoll(RedirectShape::Fixed(
                    TrashDigivolutionShape::Bottom(Declared::Fixed(1))
                )),
            }
        );
    }

    /// A type-level witness that a consumer of these plans can carry the pause. Written as a
    /// signature rather than described in a comment, so it stops compiling the day `NeedDecision`
    /// stops being how the engine suspends.
    fn settle(work: &PileWork) -> Settled<bool> {
        Ok(work.pauses())
    }

    /// The redirect is an instruction to ask a player, not an answer a classification can hold:
    /// `Sim::poll_would_trash_digivolution` returns `Result<Option<usize>, NeedDecision>`. Anything
    /// built on these plans has to be able to suspend, or BT10-084 is silently dropped.
    #[test]
    fn a_redirect_is_an_instruction_to_ask_not_an_answer() {
        for (op, label) in [
            (
                crate::OpData::TrashBottomDigivolution {
                    iid: 7,
                    count: Declared::Fixed(1),
                },
                "bottom (redirect polled)",
            ),
            (
                crate::OpData::TrashTopDigivolution { iid: 7, count: 1 },
                "top (redirect polled)",
            ),
            (
                crate::OpData::TrashChosenDigivolution {
                    iid: 7,
                    count: Declared::Fixed(1),
                    digiburst: true,
                    selected: None,
                },
                "chosen (redirect polled)",
            ),
            (
                crate::OpData::TrashDigivolutionAt {
                    iid: 7,
                    stack_indices: vec![0]
                        .into_iter()
                        .map(|position| crate::SelectedUnderCardData::test_selected(7, position))
                        .collect(),
                    count: None,
                },
                "at-index (redirect polled)",
            ),
            (
                crate::OpData::TrashBottomFacedownDigivolution { iid: 7 },
                "face-down (redirect polled)",
            ),
        ] {
            assert_eq!(settle(&pile_work(&op)).ok(), Some(true), "{label}");
        }
        for (op, label) in [
            (
                crate::OpData::TrashTopOfStack { iid: 7 },
                "top-of-stack (Q4563)",
            ),
            (
                crate::OpData::DeDigivolve { iid: 7, max: 1 },
                "de-digivolve (Q4563)",
            ),
            (crate::OpData::EndTheAttack, "names no pile"),
        ] {
            assert_eq!(settle(&pile_work(&op)).ok(), Some(false), "{label}");
        }
    }
}
