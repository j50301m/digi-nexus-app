//! BT17-071 Murmukusmon（ムルムクスモン） — Digimon / Purple / Lv.6 / DP 12000 / play 12 / Mega / Virus / [Demon Lord].
//! Digivolve: Purple/Yellow Lv.5: Cost 4.
//! Special Digivolution Condition: [Digivolve] [Darcmon] w/[HippoGryphonmon] in digivolution cards:
//!   Cost 4
//! Effect: [When Digivolving] If [Darcmon] and [HippoGryphonmon] are in this Digimon's digivolution
//!           cards, by deleting 1 of your other Digimon, you may play 1 [Ornismon] from your trash
//!           without paying the cost.
//!         [All Turns] [Once Per Turn] When one of your other Digimon is deleted, delete 1 of your
//!           opponent's Digimon with as high or lower a level as the deleted Digimon.
//! Inherited: (none)
//! Security: (none)
//! Q&A:
//!   Q2837 — the [When Digivolving] reads "you may play": after paying "by deleting 1 of your other
//!     Digimon", you MAY decline to play [Ornismon] (the delete cost is paid, the play is optional).
//!
//! - effect[0] `[When Digivolving]`: GATE = both [Darcmon] AND [HippoGryphonmon] in THIS Digimon's
//!   digivolution cards (alias-aware stack scan). If met: a labeled yes/no gate (Q2837 — "you may"),
//!   then DELETE 1 of your OTHER Digimon (the cost), then OPTIONALLY play 1 [Ornismon] from trash for
//!   free. Modeled as: gate yes/no → mandatory pick-own-to-delete → (Ornismon present) play.

use crate::card_query::catalog::bt17_071 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt17_071::DELETE_GATE;
use crate::decision::prompt::catalog::bt17_071::DELETE_OWN_PICK;

use crate::decision::prompt::catalog::bt17_071::REACTOR_PICK;

/// "1 [Ornismon] card" in the trash.
fn ornismon(d: LiveCard<'_>) -> bool {
    query::NAME_EXACT_1.matches(&d)
}

const WHEN_DIGIVOLVING_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&DELETE_GATE),
    payment: CostPlan::One(CostPart::DeleteField {
        may_decline: false,
        read: None,
        candidates: |ctx| {
            let Some(me) = ctx.self_iid.clone() else {
                return Vec::new();
            };
            // Gate: BOTH [Darcmon] AND [HippoGryphonmon] among THIS Digimon's digivolution cards (any card
            // in the stack below the top, alias-aware).
            let Some(inst) = ctx.game.battle(ctx.controller).find(|i| i.iid() == me) else {
                return Vec::new();
            };
            let has = |name: &crate::NameRef| {
                inst.under_cards(ctx.registry)
                    .any(|(_, d)| name.matches(&d))
            };
            if !(has(&crate::card_query::catalog::bt17_071::NAME_EXACT_2)
                && has(&crate::card_query::catalog::bt17_071::NAME_EXACT_3))
            {
                return Vec::new();
            }
            // "you may" (Q2837) — a labeled yes/no gate. Candidates for the cost: your OTHER Digimon.
            let own_others = ctx.all_digimons(Filter::your_digimon().exclude(Some(me)));
            if own_others.is_empty() {
                return Vec::new();
            }
            own_others
        },
        prompt: &DELETE_OWN_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        Ok(
            match pick_free_play_from_zones_step(ctx, &[Zone::Trash], ornismon)? {
                Some(play_op) => Outcome::Sequence(vec![play_op]),
                None => Outcome::Nothing,
            },
        )
    }),
});

fn on_other_deleted(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let level = CardNumber::highest(
        ctx.event
            .deletions()
            .iter()
            .filter(|m| m.owner == ctx.controller && m.iid != me)
            .map(|m| {
                m.facts
                    .as_ref()
                    .filter(|f| f.is_digimon)
                    .map_or(CardNumber::ABSENT, |f| f.level())
            }),
    );
    if !level.exists() {
        return Ok(Outcome::Nothing);
    }
    // "delete 1 of your opponent's Digimon with as high or lower a level" — mandatory when a target exists.
    Ok(
        match ctx.pick_digimon_prompt(
            Filter::opponent_digimon().max_level(level),
            false,
            &REACTOR_PICK,
        )? {
            Some(target) => Outcome::Sequence(vec![Op::Delete { iid: target }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT17-071",
    name: "ムルムクスモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Darcmon] w/[HippoGryphonmon] in digivolution cards: Cost 4
        DigivolveReq {
            name_exact: Some("ダルクモン"),
            under_name: Some("ヒポグリフォモン"),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::DEMON_LORD],
    effect_texts: &[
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
                "[When Digivolving] If [Darcmon] and [HippoGryphonmon] are in this Digimon's digivolution cards, by deleting 1 of your other Digimon, you may play 1 [Ornismon] from your trash without paying the cost.",
                "【進化時】このデジモンの進化元に「ダルクモン」と「ヒポグリフォモン」があるなら、他の自分のデジモン1体を消滅させることで、自分のトラッシュから、「オニスモン」1枚をコストを支払わずに登場できる。",
                "【進化時】若此數碼寶貝的進化元中有「貞德獸」和「仙鷹獸」，消滅我方1隻其他的數碼寶貝，從我方廢卡區中，1張「奧尼斯獸」不需耗費消耗值即可登場。",
                "【进化时】若此数码宝贝的进化源中存在“贞德兽”和“骏鹰兽”，则可消灭我方的另1只数码宝贝，并可以从我方的废弃区中，不支付费用登场1张“奥尼斯兽”。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When one of your other Digimon is deleted, delete 1 of your opponent's Digimon with as high or lower a level as the deleted Digimon.",
                "【お互いのターン】[ターンに1回]他の自分のデジモンが消滅したとき、消滅したデジモンのLv.以下の相手のデジモン1体を消滅させる。",
                "【雙方回合】［每回合1次］我方其他數碼寶貝消滅時，消滅對方1隻Lv.低於等於已消滅數碼寶貝的數碼寶貝。",
                "【双方的回合】[每回合1次]当我方的其它数码宝贝被消灭时，消灭对方1只等级不高于被消灭数码宝贝Lv.数值的数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &WHEN_DIGIVOLVING_STAGES,
            },
        ),
        Effect::new(
            When::OnAnyDeletion,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_other_deleted(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static DARCMON: CardDef = CardDef {
        number: "T-DARC",
        name: "ダルクモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static HIPPO: CardDef = CardDef {
        number: "T-HIPPO",
        name: "ヒポグリフォモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple, Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static ORNISMON: CardDef = CardDef {
        number: "T-ORN",
        name: "オニスモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(13),
        ..CardDef::EMPTY
    };
    static OWN: CardDef = CardDef {
        number: "T-OWN",
        name: "Ownmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static FOE4: CardDef = CardDef {
        number: "T-F4",
        name: "Foe4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FOE6: CardDef = CardDef {
        number: "T-F6",
        name: "Foe6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 30;
        g
    }

    #[test]
    fn special_line_present() {
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("ダルクモン")
                    && r.under_name == Some("ヒポグリフォモン")
                    && r.cost == 4)
        );
    }

    // [When Digivolving]: both [Darcmon]+[HippoGryphonmon] under → delete own → play [Ornismon] free.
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

    // §15-7-2 (Q2837): the sacrifice evades ⇒ the "by deleting 1 of your other Digimon"
    // cost was not executed ⇒ NO [Ornismon] is played from the trash.
    #[test]
    fn an_evaded_sacrifice_withholds_the_ornismon_play() {
        let reg = Registry::new(vec![&CARD, &DARCMON, &HIPPO, &ORNISMON, &OWN, &EVADER]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["T-HIPPO", "T-DARC"]));
        g.players[0].hand = vec!["BT17-071".into()];
        g.players[0].deck = vec!["T-OWN".into(); 3];
        g.players[0].battle.push(inst(2, &["T-EVA"]));
        g.players[0].trash = vec!["T-ORN".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                // The activation gate, then the ＜Evade＞ offer — both yes.
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } => {
                    let pick = if options.contains(&2) {
                        2
                    } else {
                        *options.first().unwrap_or(&2)
                    };
                    e.answer_choice(Answer::Iids(vec![pick]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(guard < 30, "decision loop did not settle");
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid == 2 && i.suspended),
            "the sacrifice evaded (suspended, still on the field)"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-ORN"),
            "§15-7-2: the cost was not executed ⇒ the [Ornismon] stays in the trash"
        );
    }

    #[test]
    fn when_digivolving_deletes_own_and_plays_ornismon() {
        let reg = Registry::new(vec![&CARD, &DARCMON, &HIPPO, &ORNISMON, &OWN]);
        let mut g = game();
        // Drive the real digivolve: Murmukusmon (hand) onto a Darcmon top whose stack holds
        // HippoGryphonmon — so both names sit among its digivolution cards.
        g.players[0].battle.push(inst(1, &["T-HIPPO", "T-DARC"])); // Darcmon top, Hippo under
        g.players[0].hand = vec!["BT17-071".into()];
        g.players[0].deck = vec!["T-OWN".into(); 3]; // §8-1-3 digivolve draw source
        g.players[0].battle.push(inst(2, &["T-OWN"])); // other Digimon to delete (the cost)
        g.players[0].trash = vec!["T-ORN".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseCards { min: 0, .. } => {
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } => {
                    let pick = if options.contains(&2) {
                        2
                    } else {
                        *options.first().unwrap_or(&2)
                    };
                    e.answer_choice(Answer::Iids(vec![pick]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "own Digimon deleted as cost"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-ORN")),
            "[Ornismon] played from trash for free"
        );
    }

    // [All Turns]: when your other Digimon (Lv5) is deleted, delete an opponent Digimon Lv≤5.
    #[test]
    fn reactor_deletes_opp_with_level_le_deleted() {
        // Helper that deletes own iid 2 (a Lv5) by effect.
        static DEL: CardDef = CardDef {
            number: "T-DEL",
            name: "Delmon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(4),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                            iid: ctx.game.test_reference(2),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &OWN, &FOE4, &FOE6, &DEL]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["BT17-071"])); // the reactor
        g.players[0].battle.push(inst(2, &["T-OWN"])); // a Lv5 other Digimon (deleted below)
        g.players[0].battle.push(inst(3, &["T-DEL"])); // the deleter
        g.players[1].battle.push(inst(10, &["T-F4"])); // Lv4 opp → target (≤5)
        g.players[1].battle.push(inst(11, &["T-F6"])); // Lv6 opp → not a target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&10) && !options.contains(&11),
                        "only Lv≤5 opp"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "own Lv5 deleted by the helper"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "opp Lv4 deleted by the reactor"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "opp Lv6 survives"
        );
    }
}
