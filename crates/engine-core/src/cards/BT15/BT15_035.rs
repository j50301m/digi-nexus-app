//! BT15-035 Geremon（ゲレモン） — Digimon / Yellow·Black / Lv.4 / DP 1000 / play 3 / Champion / Virus
//! Traits: Mollusk
//! Digivolve: Yellow/Black Lv.3: Cost 2 (a two-colour OR — two single-colour lines).
//! [Effect]
//!   [On Play] [On Deletion] By trashing 1 card with [Numemon] or [Sukamon] in its name in your hand,
//!     1 of your opponent's Digimon gains ＜Security A. -1＞ until the end of their turn.
//!   ＜Rule＞ Name: Also treated as [Numemon].
//! [Inherited]
//!   [When Attacking] 1 of your opponent's Digimon gains ＜Security A. -1＞ until the end of their turn.
//! [Security] (none)
//! Q&A: Q2516/Q2517 — the ＜Rule＞ name "Also treated as [Numemon]" is a STATIC rule (not an effect):
//!   Geremon counts as named [Numemon] in EVERY zone (hand/trash/breeding/battle/…) for any name
//!   match, and CAN be the target of an effect that names exactly [Numemon] (`also_named`). NB: as a
//!   [Numemon] in hand, Geremon itself can be the "[Numemon]-named card" trashed as this effect's cost.
//!
//! - `[On Play]/[On Deletion]` (same run): the §15-7 optional cost "trash 1 [Numemon]/[Sukamon]-named
//!   card in your hand" → grant 1 opponent Digimon ＜Security A. -1＞ until the end of THEIR turn. A
//!   labeled yes/no gate (offered whenever a payable hand card exists — §15-7-5: an opponent with no
//!   Digimon does not withhold it), then the cost-card pick, then the target pick. Cost unpaid ⇒ no grant.
//! - `also_named: ["ヌメモン"]` (§A7 alias) renders the ＜Rule＞ name.
//! - inherited `[When Attacking]` (`ActiveAt::Inherited`): no cost — grant 1 opponent Digimon
//!   ＜Security A. -1＞ until the end of their turn (forced when a target exists, skipped when none).

use crate::card_query::catalog::bt15_035 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt15_035::COST_GATE;
use crate::decision::prompt::catalog::bt15_035::COST_PICK;
use crate::decision::prompt::catalog::bt15_035::GRANT_PICK;
use crate::decision::prompt::catalog::bt15_035::INHERITED_GRANT;

/// "a card with [Numemon] or [Sukamon] in its name" (alias-aware, §A7 — Geremon itself is also
/// [Numemon], so it qualifies).
fn numemon_or_sukamon(d: LiveCard<'_>) -> bool {
    query::NAME_CONTAINS_NUMEMON.matches(&d) || query::NAME_CONTAINS_SUKAMON.matches(&d)
}

static ON_PLAY_OR_DELETION_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&COST_GATE),
    payment: CostPlan::One(CostPart::TrashHand {
        accept: |_, d| numemon_or_sukamon(d),
        count: CostCardCount::Exact(1),
        auto_single: false,
        prompt: &COST_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _input| {
        {
            // §15-7-2: pick the opponent Digimon to debuff only once the cost was actually paid.
            let Some(target) =
                ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &GRANT_PICK)?
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::GrantKeyword {
                targets: vec![target],
                keyword: Kw::SecurityAttack(-1),
                duration: common::until_their_turn_end(ctx),
            }]))
        }
    }),
});

fn inherited_when_attacking(ctx: &Ctx) -> RunResult {
    let Some(target) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &INHERITED_GRANT)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::GrantKeyword {
        targets: vec![target],
        keyword: Kw::SecurityAttack(-1),
        duration: common::until_their_turn_end(ctx),
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT15-035",
    name: "ゲレモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Black],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        // Yellow/Black Lv.3 cost 2 — a two-colour OR rendered as two single-colour lines.
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::MOLLUSK],
    also_named: &["ヌメモン"],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] 1 of your opponent's Digimon gains ＜Security A. -1＞ until the end of their turn.",
                "【アタック時】相手のターン終了まで、相手のデジモン1体に≪Sアタック-1≫を与える。",
                "【攻擊時】在對方回合結束前，造成對方1隻數碼寶貝《S攻擊-1》。",
                "【攻击时】直到对方的回合结束为止，给与对方的1只数码宝贝《安防攻击-1》效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [On Deletion]",
                "【登場時】【消滅時】",
                "【登場時】【消滅時】",
                "【登场时】【消灭时】",
            )),
            text: PromptText::new(
                "[On Play] [On Deletion] By trashing 1 card with [Numemon] or [Sukamon] in its name in your hand, 1 of your opponent's Digimon gains ＜Security A. -1＞ until the end of their turn.＜Rule＞ Name: Also treated as [Numemon].",
                "【登場時】【消滅時】自分の手札から、名称に「ヌメモン」/「スカモン」を含むカード1枚を破棄することで、相手のターン終了まで、相手のデジモン1体に≪Sアタック-1≫を与える。",
                "【登場時】【消滅時】從我方手牌中，廢除1張名稱包含「鼻涕獸」/「大便獸」的卡片，並在對方回合結束前，造成對方1隻數碼寶貝《S攻擊-1》。",
                "【登场时】【消灭时】可从我方的手牌中，丢弃1张名称中包含“鼻涕兽”/“大便兽”的卡牌，直到对方的回合结束为止，给与对方的1只数码宝贝《安防攻击-1》效果。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_PLAY_OR_DELETION_STAGES,
            },
        ),
        Effect::staged(
            When::OnDeletion,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_PLAY_OR_DELETION_STAGES,
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| inherited_when_attacking(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static NUMEMON: CardDef = CardDef {
        number: "T-NUME",
        name: "ヌメモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static Y3: CardDef = CardDef {
        number: "T-Y3",
        name: "Yellow3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_D: CardDef = CardDef {
        number: "T-OPPD",
        name: "OppDmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // also_named (Q2517): Geremon is treated as named [Numemon].
    #[test]
    fn also_named_numemon() {
        assert!(crate::test_name_is(&CARD, "ヌメモン"));
        assert!(crate::test_name_is(&CARD, "ゲレモン"));
    }

    // [On Play]: trash a [Numemon] from hand → an opponent Digimon gains ＜Security A. -1＞.
    #[test]
    fn on_play_trashes_numemon_grants_security_minus1() {
        let reg = Registry::new(vec![&CARD, &NUMEMON, &Y3, &OPP_D]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT15-035".into(), "T-NUME".into()];
        g.players[1].battle.push(inst(9, &["T-OPPD"]));
        let mut e = Engine::new(g, &reg);
        // [On Play] fires on a hard play (NOT on digivolve, which fires [When Digivolving]).
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // trash T-NUME
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![9])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-NUME"),
            "the [Numemon] cost was trashed"
        );
        assert!(
            has_keyword(c, &reg, 9, Property::SecurityAttack(-1)),
            "opp gained ＜Sec A. -1＞"
        );
    }

    // §15-7-5: the trash cost is payable, so the gate is offered with no opponent Digimon to debuff —
    // the [Numemon] really leaves the hand and the grant half finds nothing.
    #[test]
    fn the_trash_gate_is_offered_with_no_opponent_digimon() {
        let reg = Registry::new(vec![&CARD, &NUMEMON, &Y3, &OPP_D]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT15-035".into(), "T-NUME".into()];
        // the opponent controls no Digimon
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision,
            "a [Numemon] is in hand, so the cost is payable and the gate is asked"
        );
        let d = e.decision().expect("the gate");
        assert!(matches!(d.kind, DecisionKind::Optional { .. }));
        assert_eq!(d.prompt.intent, PickIntent::MayActivate);
        let mut r = e.answer_choice(crate::card_test_choices::first_complete_selection(
            &e.decision().unwrap().kind,
        ));
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-NUME"),
            "the [Numemon] cost really was trashed"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was executed — no §15-7-2 line"
        );
    }

    // No [Numemon]/[Sukamon] in hand → the cost is unpayable: no grant.
    #[test]
    fn no_cost_card_no_grant() {
        let reg = Registry::new(vec![&CARD, &Y3, &OPP_D]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-Y3"]));
        g.players[0].hand = vec!["BT15-035".into()]; // only Geremon itself (in hand) is a [Numemon]…
        g.players[1].battle.push(inst(9, &["T-OPPD"]));
        // …but it's the one being played, so the hand has no OTHER cost card after the play.
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert!(
            !has_keyword(e.committed(), &reg, 9, Property::SecurityAttack(-1)),
            "no grant"
        );
    }

    static KILLER: CardDef = CardDef {
        number: "T-KILL35",
        name: "Killmon35",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(20000),
        play_cost: CardNumber::new(15),
        ..CardDef::EMPTY
    };

    // [On Deletion]: trash a [Numemon] from hand → an opponent Digimon gains ＜Security A. -1＞.
    #[test]
    fn on_deletion_trashes_numemon_grants_security_minus1() {
        let reg = Registry::new(vec![&CARD, &NUMEMON, &OPP_D, &KILLER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's (p1's) turn — they attack and delete Geremon
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT15-035"]));
        g.players[0].battle[0].suspended = true;
        g.players[0].hand = vec!["T-NUME".into()];
        g.players[1].battle.push(inst(20, &["T-KILL35"]));
        g.players[1].battle.push(inst(9, &["T-OPPD"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 20,
            target: crate::AttackTargetData::Digimon(1),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![9])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-NUME"),
            "the [Numemon] cost was trashed"
        );
        assert!(
            has_keyword(c, &reg, 9, Property::SecurityAttack(-1)),
            "opp gained ＜Sec A. -1＞"
        );
    }

    // Inherited [When Attacking]: an opponent Digimon gains ＜Security A. -1＞ (no cost).
    #[test]
    fn inherited_when_attacking_grants_security_minus1() {
        static HOST: CardDef = CardDef {
            number: "T-HOST",
            name: "Hostmon",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(7),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &HOST, &OPP_D]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        // Geremon as a dv-card under the attacker (its inherited box live).
        g.players[0].battle.push(inst(1, &["BT15-035", "T-HOST"]));
        g.players[0].deck = vec!["T-HOST".into()];
        g.players[1].battle.push(inst(9, &["T-OPPD"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![9])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            has_keyword(c, &reg, 9, Property::SecurityAttack(-1)),
            "opp gained ＜Sec A. -1＞"
        );
    }
}
