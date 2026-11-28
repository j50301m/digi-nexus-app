//! BT12-110 Seventh Full Cluster（セブンス・フルクラスター） — Purple Option, play cost 7, [Seven Great Demon Lords].
//! Effect: [Trash][Your Turn] When one of your Digimon digivolves into [Beelzemon (X Antibody)], by
//!         returning this card to the bottom of your deck, delete 1 of your opponent's Digimon with the
//!         lowest level.
//!         [Main] Delete 1 of your opponent's Digimon with the lowest level.
//! Inherited: (none)
//! Security: [Security] Activate this card's [Main] effect.
//! Q&A: Q2246 — the {Trash} effect can trigger/activate ONLY while THIS card is in the trash. Q2247 —
//!      activating it from the trash is NOT "using an Option card": no colour requirement, no cost.
//!      Q2248 — "when using an Option" effects do NOT trigger from a {Trash} activation. Q5529 — the
//!      {Trash} effect and the digivolve-into-[Beelzemon (X Antibody)] triggers are simultaneous; the
//!      player chooses the order.
//!
//! Whole-card ownership. Boxes:
//!
//! - effect[1] `[Main]` / effect[2] `[Security]` share the lowest-level delete (no trash cost).

use crate::card_query::catalog::bt12_110 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt12_110::MAIN_DELETE;
use crate::decision::prompt::catalog::bt12_110::TRASH_COST_GATE;
use crate::decision::prompt::catalog::bt12_110::TRASH_DELETE;

/// Delete-lowest-level op for the chosen opponent Digimon, using `prompt`. "Lowest level" = the min
/// printed level among LEVELLED opponent Digimon (a no-level card — §2-9 — can't be "lowest level",
/// ST16-12/ST22-14 precedent); a tie is a real pick. Returns the (single) delete op, or none.
fn delete_lowest_level(ctx: &Ctx, prompt: &PromptRef) -> Result<Option<Op>, NeedDecision> {
    let min_level = CardNumber::lowest(
        ctx.all_digimons(Filter::opponent_digimon())
            .into_iter()
            .map(|iid| {
                top_card_def(ctx.game, ctx.registry, iid)
                    .map_or(CardNumber::ABSENT, |d| d.effective_level())
            }),
    );
    let lvl = min_level;
    if !lvl.exists() {
        return Ok(None); // no levelled opponent Digimon
    };
    Ok(ctx
        .pick_digimon_prompt(
            Filter::opponent_digimon().min_level(lvl).max_level(lvl),
            false,
            prompt,
        )?
        .map(|iid| Op::Delete { iid }))
}

fn main_seventh(ctx: &Ctx) -> RunResult {
    Ok(match delete_lowest_level(ctx, &MAIN_DELETE)? {
        Some(op) => Outcome::Sequence(vec![op]),
        None => Outcome::Nothing,
    })
}

/// N3 `[Trash][Your Turn]` reactor.
const TRASH_REACTOR_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        // [Your Turn].
        if ctx.game.turn() != ctx.controller {
            return false;
        }
        // "one of YOUR Digimon digivolves into [Beelzemon (X Antibody)]" — the digivolving instance is
        // controller-owned and its NEW top is BT12-085 (alias-aware).
        let Event::Digivolved { iid, .. } = ctx.event.clone() else {
            return false;
        };
        let into_beelzemon_x = ctx
            .game
            .battle(ctx.controller)
            .find(|i| i.iid() == iid)
            .and_then(|i| top_card_def(ctx.game, ctx.registry, i.iid()))
            .is_some_and(|d| d.matches_name(&query::NAME_EXACT_1));
        if !into_beelzemon_x {
            return false;
        }
        // Confirm THIS copy is still in the controller's trash (Q2246 — it acts from the trash).
        let Some(_idx) = ctx.source_trash_index() else {
            return false;
        };

        // Cost: return THIS card to the deck bottom (Q2247: no colour / cost otherwise). Then delete the
        // lowest-level opponent Digimon.
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&TRASH_COST_GATE),
        payment: CostPlan::One(CostPart::ReturnThisTrashToDeck { bottom: true }),
        benefit: &EffectStage::Process(|ctx, _| {
            Ok(match delete_lowest_level(ctx, &TRASH_DELETE)? {
                Some(op) => Outcome::Sequence(vec![op]),
                None => Outcome::Nothing,
            })
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT12-110",
    name: "セブンス・フルクラスター",
    card_type: CardType::Option,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(7),
    traits: &[crate::TypeTrait::SEVEN_GREAT_DEMON_LORDS],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-main",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Activate this card's [Main] effect.",
                "【セキュリティ】このカードの【メイン】効果を発揮する。",
                "【安全區】發揮此張卡片的【主要】效果。",
                "【安防】发动此卡牌的【主要】效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] Delete 1 of your opponent’s Digimon with the lowest level.",
                "【メイン】最もLv.の低い相手のデジモン1体を消滅させる。",
                "【主要】消滅對方1隻Lv.最低的數碼寶貝。",
                "【主要】消灭对方1只Lv.最低的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-r0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Trash][Your Turn]",
                "[トラッシュ]【自分のターン】",
                "[廢卡區]【我方回合】",
                "[废弃区]【我方的回合】",
            )),
            text: PromptText::new(
                "[Trash][Your Turn] When one of your Digimon digivolves into [Beelzemon (X Antibody)], by returning this card to the bottom of your deck, delete 1 of your opponent’s Digimon with the lowest level.",
                "[トラッシュ]【自分のターン】自分のデジモンが「ベルゼブモンX抗体」に進化したとき、このカードをデッキの下に戻すことで、最もLv.の低い相手のデジモン1体を消滅させる。",
                "[廢卡區]【我方回合】我方數碼寶貝進化成「墮天地獄獸X抗體」時，將這張卡片放回卡組下面，並消滅對方1隻Lv.最低的數碼寶貝。",
                "[废弃区]【我方的回合】当我方的数码宝贝进化成“别西卜兽X抗体”时，可将此卡牌放回到卡组最下方，并消灭对方1只Lv.最低的数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Trash,
                uses_per_turn: 0,
                condition: None,
                stages: &TRASH_REACTOR_STAGES,
            },
        ),
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_seventh(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| main_seventh(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static PURPLE: CardDef = CardDef {
        number: "T-PUR",
        name: "Purplemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // The named digivolve result (BT12-085 Beelzemon (X Antibody)).
    static BEELZE_X: CardDef = CardDef {
        number: "BT12-085",
        name: "ベルゼブモンX抗体",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(13),
        digivolve: &[DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 0,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static LV5: CardDef = CardDef {
        number: "T-L5",
        name: "Lv5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static FOE_L3: CardDef = CardDef {
        number: "T-FL3",
        name: "FoeL3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE_L6: CardDef = CardDef {
        number: "T-FL6",
        name: "FoeL6mon",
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
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 100;
        g
    }

    // [Main]: delete the LOWEST-level opponent (the L3 over the L6).
    #[test]
    fn main_deletes_lowest_level() {
        let reg = Registry::new(vec![&CARD, &PURPLE, &FOE_L3, &FOE_L6]);
        let mut g = game();
        g.players[0].hand = vec!["BT12-110".into()];
        g.players[0].battle.push(inst(1, &["T-PUR"])); // §4-22 purple
        g.players[1].battle.push(inst(10, &["T-FL3"])); // L3 = lowest
        g.players[1].battle.push(inst(11, &["T-FL6"])); // L6
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&10) && !options.contains(&11),
                        "only the lowest level"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "L3 (lowest) deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "L6 survives"
        );
    }

    // [Trash][Your Turn]: digivolving into [Beelzemon (X Antibody)] returns the trash card to the deck
    // bottom and deletes the lowest-level opponent Digimon.
    #[test]
    fn trash_reactor_on_beelzemon_x_returns_self_and_deletes_lowest() {
        let reg = Registry::new(vec![&CARD, &PURPLE, &BEELZE_X, &LV5, &FOE_L3, &FOE_L6]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["T-L5"])); // a Lv.5 to digivolve into Beelzemon (X)
        g.players[0].hand = vec!["BT12-085".into()]; // the X-Antibody Mega in hand
        g.players[0].deck = vec!["T-PUR".into(); 3]; // §8-1-3 digivolve draw source
        g.players[0].trash = vec!["BT12-110".into()]; // the [Trash] reactor sits in the trash
        g.players[1].battle.push(inst(10, &["T-FL3"])); // L3 = lowest
        g.players[1].battle.push(inst(11, &["T-FL6"])); // L6
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        // The reactor fired: it returned itself out of the trash (to the deck bottom)...
        assert!(
            !c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"BT12-110".to_string()),
            "reactor left the trash"
        );
        assert_eq!(
            c.players[0].deck.first().map(|card| card.as_str()),
            Some("BT12-110"),
            "to the deck bottom"
        );
        // ...and deleted the lowest-level opponent Digimon.
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "L3 (lowest) deleted by the reactor"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "L6 survives"
        );
    }

    // effect[2] [Security]: activates the same [Main] body — delete the lowest-level opponent.
    #[test]
    fn security_activates_main_deletes_lowest_level() {
        let reg = Registry::new(vec![&CARD, &FOE_L3, &FOE_L6]);
        let mut g = game();
        g.turn = 1; // p1 attacks; p0's security is BT12-110
        g.memory = 0; // §16-16: not already on p0's side, or the attack is illegal
        g.players[1].battle.push(inst(1, &["T-FL6"])); // p1 attacker (not the lowest level)
        g.players[1].battle.push(inst(2, &["T-FL3"])); // the lowest-level opponent-of-p0 Digimon
        g.players[0].security = vec!["BT12-110".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&2) && !options.contains(&1),
                        "only the lowest level"
                    );
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 2),
            "[Security] deleted the lowest-level opponent Digimon"
        );
    }

    // A non-Beelzemon Lv.4 → Lv.5 pair (to show the reactor stays inert on a different digivolve).
    static L4: CardDef = CardDef {
        number: "T-L4",
        name: "Fourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static L5B: CardDef = CardDef {
        number: "T-L5B",
        name: "Fivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        digivolve: &[DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 0,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };

    // [Trash] does NOT fire when digivolving into something OTHER than [Beelzemon (X Antibody)].
    #[test]
    fn trash_reactor_inert_on_other_digivolve() {
        let reg = Registry::new(vec![&CARD, &PURPLE, &FOE_L3, &L4, &L5B]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["T-L4"]));
        g.players[0].hand = vec!["T-L5B".into()]; // digivolve into a NON-Beelzemon Lv.5
        g.players[0].deck = vec!["T-PUR".into(); 3];
        g.players[0].trash = vec!["BT12-110".into()];
        g.players[1].battle.push(inst(10, &["T-FL3"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"BT12-110".to_string()),
            "reactor inert (not Beelzemon X)"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "no deletion"
        );
    }
    #[test]
    fn trash_activation_can_decline_the_return_cost() {
        let reg = Registry::new(vec![&CARD, &PURPLE, &BEELZE_X, &LV5, &FOE_L3]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &[LV5.number]));
        g.players[0].hand = vec![BEELZE_X.number.into()];
        g.players[0].trash = vec![CARD.number.into()];
        g.players[0].deck = vec![PURPLE.number.into(); 3];
        g.players[1].battle.push(inst(10, &[FOE_L3.number]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1
            }),
            StepResult::AwaitDecision
        );
        assert!(matches!(
            e.decision().unwrap().kind,
            DecisionKind::Optional { .. }
        ));
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
        assert_eq!(e.committed().players[0].trash, [CARD.number]);
        assert_eq!(e.committed().players[0].deck.len(), 2);
        assert_eq!(e.committed().players[1].battle.len(), 1);
    }
}
