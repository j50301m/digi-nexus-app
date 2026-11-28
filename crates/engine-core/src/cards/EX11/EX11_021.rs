//! EX11-021 Kokeshimon（コケシモン） — Digimon / Yellow·Purple / Lv.4 / DP 6000 / play cost 5 / Champion / Data /
//!   [Puppet]/[LIBERATOR].
//! Digivolve: Yellow·Purple Lv.3: Cost 3.
//! [Special Digivolution Condition]
//!   [Digivolve] Lv.3 w/[Puppet] trait: Cost 2
//! [Effect]
//!   [When Digivolving] If you have 1 or fewer Tamers, you may play 1 [Mirai Kinosaki] from your hand
//!     without paying the cost.
//! [Inherited]
//!   [Opponent's Turn] [Once Per Turn] When one of your opponent's Digimon attacks, by deleting 1 of
//!     your other Digimon, end that attack.
//! [Security] (none)
//! Q&A:
//!   Q5806 — the inherited "by deleting 1 of your other Digimon" is a COST (§15-7): if you can't
//!           delete such a Digimon, the attack is NOT ended.
//!   Q5807 — "end the attack" transitions straight to the end-of-attack timing (no counter / block).
//!   Q5808 — it ends even an effect-immune attacker's attack (a timing change, not targeting).

use crate::card_query::catalog::ex11_021 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex11_021::END_COST_PICK;
use crate::decision::prompt::catalog::ex11_021::END_GATE;
use crate::decision::prompt::catalog::ex11_021::PLAY_MIRAI_GATE;

/// "1 [Mirai Kinosaki]" — a Tamer card named [Mirai Kinosaki] (alias-aware).
fn mirai_kinosaki(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Tamer && query::NAME_EXACT_1.matches(&d)
}

/// The controller's field Tamer count (BT10-106 idiom).
fn own_tamer_count(ctx: &Ctx) -> usize {
    ctx.game
        .battle(ctx.controller)
        .filter(|i| top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_tamer()))
        .count()
}

/// `[When Digivolving]`: if you have 1 or fewer Tamers, you may play 1 [Mirai Kinosaki] from your
/// hand for free.
fn when_digivolving(ctx: &ActivationCtx) -> RunResult {
    if own_tamer_count(ctx) > 1 {
        return Ok(Outcome::Nothing); // "if you have 1 or fewer Tamers"
    }
    play_one_card_from_zones_gated(ctx, &[Zone::Hand], mirai_kinosaki, &PLAY_MIRAI_GATE)
}

/// Inherited `[Opponent's Turn][Once Per Turn]`: when an opponent's Digimon attacks, by deleting 1
/// of your OTHER Digimon, end the attack.
const INHERITED_END_ATTACK_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&END_GATE),
    payment: CostPlan::One(CostPart::DeleteField {
        may_decline: false,
        read: None,
        candidates: |ctx| {
            let Some(me) = ctx.self_iid.clone() else {
                return Vec::new();
            };
            // §15-7 cost candidates: your OTHER Digimon. No payable cost → the "by" fails (Q5806).
            let cost_cands = ctx.all_digimons(Filter::your_digimon().exclude(Some(me)));
            if cost_cands.is_empty() {
                return Vec::new();
            }
            cost_cands
        },
        prompt: &END_COST_PICK,
    }),
    benefit: &EffectStage::Process(|_ctx, _| Ok(Outcome::Sequence(vec![Op::EndTheAttack]))),
});

pub static CARD: CardDef = CardDef {
    number: "EX11-021",
    name: "コケシモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Purple],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        // §4-24: the printed Yellow·Purple Lv.3 line = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.3 w/[Puppet] trait: Cost 2 (no colour gate).
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["パペット型"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::PUPPET, crate::TypeTrait::LIBERATOR],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Opponent's Turn] [Once Per Turn]",
                "【相手のターン】[ターンに1回]",
                "【對方回合】［每回合1次］",
                "【对方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Opponent's Turn] [Once Per Turn] When one of your opponent's Digimon attacks, by deleting 1 of your other Digimon, end that attack.",
                "【相手のターン】[ターンに1回]相手のデジモンがアタックしたとき、他の自分のデジモン1体を消滅させることで、そのアタックを終了する。",
                "【對方回合】［每回合1次］對方的數碼寶貝攻擊時，消滅我方1隻其他的數碼寶貝，並使該攻擊結束。",
                "【对方的回合】[每回合1次]当对方的数码宝贝进行攻击时，可消灭我方的另1只数码宝贝，并结束该次攻击。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] If you have 1 or fewer Tamers, you may play 1 [Mirai Kinosaki] from your hand without paying the cost.",
                "【進化時】自分のテイマーが1体以下なら、自分の手札から、「城之崎観来」1枚をコストを支払わずに登場できる。",
                "【進化時】若我方馴獸師在1隻以下，從我方手牌中，1張「城之崎觀來」不需耗費消耗值即可登場。",
                "【进化时】若我方场上存在的驯兽师不多于1张，则可以从我方的手牌中，不支付费用登场1张“城之崎观来”。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving(ctx),
            },
        ),
        Effect::staged(
            When::WhenOpponentAttacks,
            StagedEffectBox {
                turn: TurnScope::OpponentTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                stages: &INHERITED_END_ATTACK_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Mirai Kinosaki] Tamer hand card (the [When Digivolving] free-play target).
    static MIRAI: CardDef = CardDef {
        number: "T-MIRAI",
        name: "城之崎観来",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A plain Tamer (to overfill the "1 or fewer Tamers" gate).
    static PLAIN_TAMER: CardDef = CardDef {
        number: "T-PT",
        name: "Plaintamer",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // A Lv.3 [Puppet] base to digivolve Kokeshimon from.
    static LV3: CardDef = CardDef {
        number: "T-L3",
        name: "Threemon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::PUPPET],
        ..CardDef::EMPTY
    };
    static OTHER: CardDef = CardDef {
        number: "T-OTH",
        name: "Othermon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP4: CardDef = CardDef {
        number: "T-O4",
        name: "Oppfour",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static SEC: CardDef = CardDef {
        number: "T-SEC",
        name: "Securitymon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn data_lines() {
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "dual-colour = OR lines"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["パペット型"] && r.cost == 2)
        );
    }

    // [When Digivolving] with 0 Tamers in play: may play 1 [Mirai Kinosaki] from hand for free.
    #[test]
    fn when_digivolving_plays_mirai() {
        let reg = Registry::new(vec![&CARD, &LV3, &MIRAI]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-L3"]));
        g.players[0].hand = vec!["EX11-021".into(), "T-MIRAI".into()];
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
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                // The digivolve cost-line choice (T-L3 matches both the Yellow Lv.3 line and the
                // cheaper [Puppet] Lv.3 line → distinct costs prompt a ChooseMode) needs a Number.
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-MIRAI")),
            "[Mirai Kinosaki] Tamer played from hand for free"
        );
    }

    // [When Digivolving] gate: with 2 Tamers already in play the box does NOTHING (revert-proof).
    #[test]
    fn when_digivolving_gated_by_two_tamers() {
        let reg = Registry::new(vec![&CARD, &MIRAI, &PLAIN_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX11-021"]));
        g.players[0].battle.push(inst(2, &["T-MIRAI"])); // a Tamer in play
        g.players[0].battle.push(inst(3, &["T-PT"])); // a second Tamer → count = 2 > 1
        g.players[0].hand = vec!["T-MIRAI".into()];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX11-021".into()),
            0,
            crate::LiveEvent::Digivolved {
                iid: 1,
                dna: false,
                from_trash: false,
                by_effect: false,
                levels: None,

                source_was_digimon: false,
            },
            When::WhenDigivolving,
            None,
            None,
            None,
            &[],
            0,
        ))
        .test_activation();
        assert!(matches!(
            when_digivolving(&ctx).expect("no pause"),
            crate::OutcomeData::Nothing
        ));
    }

    // Inherited [Opponent's Turn]: by deleting 1 of your OTHER Digimon, end the opponent's attack.
    // A ＜Evade＞ Digimon: its owner may suspend it instead of letting it be deleted (§16-22).
    static EVADER: CardDef = CardDef {
        number: "T-EVA",
        name: "Evademon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        properties: &[Property::Evade],
        ..CardDef::EMPTY
    };

    // §15-7-2 (Q4775): the sacrifice evades ⇒ the "by deleting 1 of your other Digimon"
    // cost was not executed ⇒ the attack is NOT ended and the security check happens as usual.
    #[test]
    fn an_evaded_sacrifice_does_not_end_the_attack() {
        let reg = Registry::new(vec![&CARD, &TOP, &EVADER, &OPP4, &SEC]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn — p1 attacks
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX11-021", "T-TOP"]));
        g.players[0].battle.push(inst(2, &["T-EVA"]));
        g.players[0].security = vec!["T-SEC".into(), "T-SEC".into()];
        g.players[1].battle.push(inst(10, &["T-O4"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                // The activation gate, then the ＜Evade＞ offer — both yes.
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(guard < 20, "decision loop did not settle");
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid == 2 && i.suspended),
            "the sacrifice evaded (suspended, still on the field)"
        );
        assert_eq!(
            c.players[0].security.len(),
            1,
            "§15-7-2: the cost was not executed ⇒ the attack was NOT ended (one security checked)"
        );
    }

    #[test]
    fn inherited_ends_attack_by_deleting_other() {
        let reg = Registry::new(vec![&CARD, &TOP, &OTHER, &OPP4, &SEC]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn — p1 attacks
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 0;
        g.next_iid = 30;
        // p0's Kokeshimon under a Lv.5 top → inherited [Opponent's Turn] live.
        g.players[0].battle.push(inst(1, &["EX11-021", "T-TOP"]));
        g.players[0].battle.push(inst(2, &["T-OTH"])); // the OTHER Digimon (cost)
        g.players[0].security = vec!["T-SEC".into(), "T-SEC".into()];
        g.players[1].battle.push(inst(10, &["T-O4"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(
                        options,
                        vec![2],
                        "only the OTHER friendly Digimon is a cost target"
                    );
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
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the other Digimon deleted (cost)"
        );
        assert_eq!(
            c.players[0].security.len(),
            2,
            "the attack was ended before the security check"
        );
    }
}
