//! BT20-067 Soulmon（ソウルモン） — Digimon / Purple / Lv.4 / DP 4000 / play cost 4 / Champion / Virus / [Ghost].
//! Digivolve: Purple Lv.3: Cost 2.
//! [Effect]
//!   [On Play] [When Digivolving] 1 of your Digimon gains ＜Retaliation＞ until the end of your
//!     opponent's turn.
//! [Inherited]
//!   [On Deletion] By trashing 1 card in your hand, delete 1 of your opponent's level 4 or lower
//!     Digimon.
//! [Security] (none)
//!
//! References: §15-7, §15-7-5, §2-3-1.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt20_067::DELETE_GATE;
use crate::decision::prompt::catalog::bt20_067::DELETE_TARGET_PICK;
use crate::decision::prompt::catalog::bt20_067::DELETE_TRASH_PICK;
use crate::decision::prompt::catalog::bt20_067::RETALIATION_PICK;

/// `[On Play]`/`[When Digivolving]`: grant 1 of your Digimon ＜Retaliation＞ until opp turn end.
fn grant_retaliation(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(Filter::your_digimon(), false, &RETALIATION_PICK)?
    else {
        return Ok(Outcome::Nothing); // no Digimon to grant
    };
    Ok(Outcome::Sequence(vec![Op::GrantKeyword {
        targets: vec![target],
        keyword: Kw::Retaliation,
        duration: until_their_turn_end(ctx),
    }]))
}

/// Inherited `[On Deletion]`: by trashing 1 hand card, delete 1 opponent Lv.4-or-lower Digimon.
static INHERITED_ON_DELETION_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.own_hand().is_empty() {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&DELETE_GATE),
        payment: CostPlan::One(CostPart::TrashHand {
            accept: |_, _| true,
            count: CostCardCount::Exact(1),
            auto_single: false,
            prompt: &DELETE_TRASH_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            // §15-7-2 / §15-8-3-7: the targets are read, and chosen, on the post-cost board.
            let targets = le4_opponents(ctx);
            if targets.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let Some(victim) = ctx
                .pick_from_iids_prompt(targets, 1, 1, &DELETE_TARGET_PICK)?
                .first()
                .cloned()
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::Delete { iid: victim }]))
        }),
    }),
};

/// The opponent's level-4-or-lower field Digimon. Ruling 57 invariant A (§2-9-2 / Q2807): a
/// LEVEL-LESS Digimon is outside the level continuum, so "level 4 or lower" never selects it.
fn le4_opponents(ctx: &Ctx) -> Vec<Iid> {
    ctx.all_digimons(Filter::opponent_digimon())
        .into_iter()
        .filter(|iid| top_level(ctx.game, ctx.registry, iid.clone()).matches(|l| l <= 4))
        .collect()
}

pub static CARD: CardDef = CardDef {
    number: "BT20-067",
    name: "ソウルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::GHOST],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] By trashing 1 card in your hand, delete 1 of your opponent's level 4 or lower Digimon.",
                "【消滅時】自分の手札1枚を破棄することで、Lv.4以下の相手のデジモン1体を消滅させる。",
                "【消滅時】廢除我方手牌1張，消滅對方1隻Lv.4以下的數碼寶貝。",
                "【消灭时】可丢弃我方的1张手牌，并消灭对方1只等级不高于Lv.4的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] 1 of your Digimon gains ＜Retaliation＞ until the end of your opponent's turn.",
                "【登場時】【進化時】相手のターン終了まで、自分のデジモン1体は≪道連れ≫を得る。",
                "【登場時】【進化時】在對方回合結束前，我方1隻數碼寶貝獲得《同行》。",
                "【登场时】【进化时】直到对方的回合结束为止，我方的1只数码宝贝获得《同归于尽》效果。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| grant_retaliation(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| grant_retaliation(ctx),
            },
        ),
        Effect::staged(
            When::OnDeletion,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                stages: &INHERITED_ON_DELETION_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC3: CardDef = CardDef {
        number: "T-SRC3",
        name: "Src3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP4: CardDef = CardDef {
        number: "T-OPP4",
        name: "Opp4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPP5: CardDef = CardDef {
        number: "T-OPP5",
        name: "Opp5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 6;
        g.next_iid = 30;
        g
    }

    // [When Digivolving]: digivolve Soulmon onto a Lv.3 source → grant it ＜Retaliation＞.
    #[test]
    fn when_digivolving_grants_retaliation() {
        let reg = Registry::new(vec![&CARD, &SRC3]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-SRC3"]));
        g.players[0].hand = vec!["BT20-067".into()];
        g.players[0].deck = vec!["T-SRC3".into()]; // §8-1-3 digivolve draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Retaliation),
            "Soulmon granted ＜Retaliation＞"
        );
    }

    // box0 [On Play] (same body as box1): grant 1 of your Digimon ＜Retaliation＞, via a real play.
    #[test]
    fn on_play_grants_retaliation() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = base();
        g.players[0].hand = vec!["BT20-067".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![30])), // self
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            crate::has_keyword(c, &reg, 30, Property::Retaliation),
            "Soulmon granted ＜Retaliation＞ to itself"
        );
    }

    // Inherited [On Deletion]: Soulmon buried under a host that is deleted (§17 DP→0) → by trashing a
    // hand card, delete an opponent's Lv.4 Digimon (the Lv.5 is NOT a legal target).
    #[test]
    fn inherited_on_deletion_trashes_and_deletes_le4() {
        let reg = Registry::new(vec![&CARD, &HOST, &OPP4, &OPP5, &SRC3]);
        let mut g = base();
        let mut carrier = inst(1, &["BT20-067", "T-HOST"]); // Soulmon buried under HOST (Lv.5/9000)
        carrier.buffs_mut().push(Buff::rule(
            BuffKind::Dp(-9000),
            crate::DurationData::ThisTurn,
        ));
        g.players[0].battle.push(carrier);
        g.players[1].battle.push(inst(2, &["T-OPP4"]));
        g.players[1].battle.push(inst(3, &["T-OPP5"]));
        g.players[0].hand = vec!["T-SRC3".into()];
        let mut e = Engine::new(g, &reg);
        // AdvancePhase runs the §17 rule check → HOST hits 0 DP → deleted → Soulmon's inherited
        // [On Deletion] fires.
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { options, .. } => {
                    // pick the Lv.4 (iid 2) if offered; the Lv.5 must not be an option.
                    assert!(!options.contains(&3), "Lv.5 is not a legal target");
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 2),
            "the opponent's Lv.4 Digimon was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 3),
            "the opponent's Lv.5 Digimon survives (not a legal target)"
        );
        assert!(
            c.players[0].hand.is_empty(),
            "the hand card was trashed as the cost"
        );
    }

    // §15-7-5: with only a Lv.5 opponent on the board the gate is still offered, and saying yes
    // really trashes the hand card — the delete simply finds nobody.
    #[test]
    fn the_delete_gate_is_offered_with_no_le4_target() {
        let reg = Registry::new(vec![&CARD, &HOST, &OPP5, &SRC3]);
        let mut g = base();
        let mut carrier = inst(1, &["BT20-067", "T-HOST"]);
        carrier.buffs_mut().push(Buff::rule(
            BuffKind::Dp(-9000),
            crate::DurationData::ThisTurn,
        ));
        g.players[0].battle.push(carrier);
        g.players[1].battle.push(inst(3, &["T-OPP5"])); // Lv.5 only — no ≤Lv.4 target
        g.players[0].hand = vec!["T-SRC3".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && d.prompt.processing_label.as_ref().or(d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref()))
                    == Some(&DELETE_GATE)
                && d.prompt.intent == PickIntent::MayActivate
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&DELETE_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(
            saw_gate,
            "the delete gate was offered with an empty benefit"
        );
        let c = e.committed();
        assert!(c.players[0].hand.is_empty(), "the cost was really paid");
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 3),
            "the Lv.5 opponent is untouched"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was paid, so no processing-condition-unmet"
        );
    }

    // Inherited [On Deletion] REVERT-PROOF: an EMPTY hand can't pay the trash cost → no delete.
    #[test]
    fn inherited_on_deletion_empty_hand_no_delete() {
        let reg = Registry::new(vec![&CARD, &HOST, &OPP4]);
        let mut g = base();
        let mut carrier = inst(1, &["BT20-067", "T-HOST"]);
        carrier.buffs_mut().push(Buff::rule(
            BuffKind::Dp(-9000),
            crate::DurationData::ThisTurn,
        ));
        g.players[0].battle.push(carrier);
        g.players[1].battle.push(inst(2, &["T-OPP4"]));
        g.players[0].hand = vec![]; // empty → cost unpayable
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 2),
            "no payable cost → the opponent's Digimon survives"
        );
    }
}
