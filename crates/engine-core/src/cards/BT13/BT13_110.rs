//! BT13-110 Royal Knights of the Purge（粛清のロイヤルナイツ） — Option / White / play 6, [Royal Knight]
//! [Effect]
//!   [Main] ＜Draw 1＞. You may place 1 Digimon card from your hand as the bottom digivolution card of
//!     1 of your [King Drasil_7D6] in the breeding area. Then, place this card in the battle area.
//!   [Main] ＜Delay＞
//!     ・Play 1 [Royal Knight] trait card from the digivolution cards of your Digimon in the breeding
//!       area without paying the cost. [On Play] effects on Digimon played by this effect don't
//!       activate, and they gain ＜Rush＞ for the turn.
//! [Inherited] (none)
//! [Security] [Security] Place this card in the battle area.
//!
//! References: .

use crate::card_query::catalog::bt13_110 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt13_110::DELAY_GATE;
use crate::decision::prompt::catalog::bt13_110::DELAY_PICK;
use crate::decision::prompt::catalog::bt13_110::PLACE_CARD_PICK;
use crate::decision::prompt::catalog::bt13_110::PLACE_HOST_PICK;

/// The controller's breeding [King Drasil_7D6] hosts.
fn breeding_king_drasil(ctx: &Ctx) -> Vec<Iid> {
    let p = ctx.controller;
    {
        ctx.game
            .breeding(p)
            .filter(|i| {
                field_top_card_def(ctx.game, ctx.registry, i.iid())
                    .is_some_and(|d| d.matches_name(&query::NAME_EXACT_1))
            })
            .map(|i| i.iid())
            .collect()
    }
}

// On-use [Main]: ＜Draw 1＞, optionally place a hand Digimon under a breeding King Drasil, then place
// this Option in the battle area.
fn main_draw_place_then_battle(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::then_sequence(
        vec![Op::Draw { player: p, n: 1 }],
        |ctx, _| place_then_battle(ctx),
    ))
}

fn place_then_battle(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    // "You may place 1 Digimon card from your hand as the bottom dv-card of a breeding King Drasil."
    let hosts = breeding_king_drasil(ctx);
    let hand_digimon: Vec<usize> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry
                .get(c)
                .is_some_and(|d| d.printed_card_type() == CardType::Digimon)
        })
        .map(|(i, _)| i)
        .collect();
    if !hosts.is_empty() && !hand_digimon.is_empty() {
        let opts: Vec<CardId> = hand_digimon
            .iter()
            .map(|&i| ctx.game.own_hand()[i].clone())
            .collect();
        if let Some(&pos) = ctx
            .pick_from_cards_prompt(opts, 0, 1, &PLACE_CARD_PICK)?
            .first()
            && let Some(&hand_index) = hand_digimon.get(pos)
        {
            let host = match hosts.as_slice() {
                [only] => Some(only.clone()),
                _ => ctx
                    .pick_from_iids_prompt(hosts, 1, 1, &PLACE_HOST_PICK)?
                    .into_iter()
                    .next(),
            };
            if let Some(host) = host {
                ops.push(Op::PlaceHandCardUnderAsDigivolution {
                    host,
                    hand_index,
                    bottom: true,
                });
            }
        }
    }
    // "Then, place this card in the battle area." (independent — happens regardless of the placement).
    ops.push(Op::PlaceThisOptionInBattle);
    Ok(Outcome::Sequence(ops))
}

/// A breeding Digimon's [Royal Knight]-trait under-card (host iid, stack index).
fn breeding_rk_under_cards(ctx: &Ctx) -> Vec<(Iid, usize, CardId)> {
    let p = ctx.controller;
    let mut out: Vec<(Iid, usize, CardId)> = Vec::new();
    {
        for inst in ctx.game.breeding(p) {
            for (pos, source_id, d) in inst.under_cards_with_ids(ctx.registry) {
                let is_rk = d.is_digimon_card()
                    && crate::card_query::catalog::bt13_110::TRAIT_EXACT_1.matches(&d);
                if is_rk {
                    out.push((inst.iid(), pos, source_id.to_string()));
                }
            }
        }
    }
    out
}

// In-battle ＜Delay＞ payload: trash this Option, then play 1 [Royal Knight] from a breeding Digimon's
// under-cards for free, suppressing [On Play] + granting ＜Rush＞ for the turn.
const DELAY_PLAY_RK_FROM_BREEDING_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(_iid) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7-4: "by trashing this card in your battle area" is optional — the gate is the run's
        // first question, and the play it buys is mandatory ("Play 1 …", no "may").

        // §16-17: trashing this Option is the activation cost.
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::Delay,
        offer: CostOffer::Optional(&DELAY_GATE),
        payment: CostPlan::One(CostPart::TrashSelfOption),
        benefit: &EffectStage::Process(|ctx, _| {
            let cands = breeding_rk_under_cards(ctx);
            if cands.is_empty() {
                return Ok(Outcome::Nothing);
            }

            let Some(selected) = ctx
                .for_play(
                    ctx.controller,
                    CardZone::Under,
                    ctx.choose_under_locations_prompt(
                        &cands
                            .iter()
                            .map(|&(ref host, position, _)| (host.clone(), position))
                            .collect::<Vec<_>>(),
                        (1, 1),
                        &DELAY_PICK,
                    ),
                )?
                .first()
                .cloned()
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::PlayUnderCardAsDigimon {
                card: selected,
                payment: Payment::WithoutPaying,
                trigger_on_play: false, // "[On Play] effects … don't activate"
                then_grant: Some((Kw::Rush, Duration::ThisTurn)), // "they gain ＜Rush＞ for the turn"
            }]))
        }),
    }),
};

fn security_place_in_battle(_: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::PlaceThisOptionInBattle]))
}

pub static CARD: CardDef = CardDef {
    number: "BT13-110",
    name: "粛清のロイヤルナイツ",
    card_type: CardType::Option,
    colors: &[Color::White],
    play_cost: CardNumber::new(6),
    traits: &[crate::TypeTrait::ROYAL_KNIGHT],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-place",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Place this card in the battle area.",
                "【セキュリティ】このカードをバトルエリアに置く。",
                "【安全區】將此卡片放置在戰鬥區。",
                "【安防】此卡牌置于战斗区。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] ＜Draw 1＞. You may place 1 Digimon card from your hand as the bottom digivolution card of 1 of your [King Drasil_7D6] in the breeding area. Then, place this card in the battle area.",
                "【メイン】≪1ドロー≫。自分の手札から、デジモンカード1枚を育成エリアの自分の「イグドラシル_7D6」1体の進化元の下に置ける。その後、このカードをバトルエリアに置く。",
                "【主要】《1抽》。從我方手牌中，可將1張數碼寶貝卡放置在我方育成區1隻「世界樹_7D6」的進化元下面。之後，將此卡片放置在戰鬥區。",
                "【主要】《抽1张卡》。可以从我方的手牌中，将1张数码宝贝卡牌置于我方养成区中1只“世界树_7D6”的进化源最下方。此后，此卡牌置于战斗区。",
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
                "[Main] ＜Delay＞ ・ Play 1 [Royal Knight] trait card from the digivolution cards of your Digimon in the breeding area without paying the cost. [On Play] effects on Digimon played by this effect don't activate, and they gain ＜Rush＞ for the turn.",
                "【メイン】≪ディレイ≫（置いた次のターン以降にこのカードを破棄することで、効果を発揮する）・育成エリアの自分のデジモンの進化元の特徴に「ロイヤルナイツ」を持つカード1枚をコストを支払わずに登場させる。この効果で登場したデジモンの【登場時】効果は発揮せず、このターンの間、≪速攻≫を得る。",
                "【主要】《延遲》（在放置後的下一個回合之後廢除此張卡片，即可發揮的效果）・我方育成區數碼寶貝的進化元中1張擁有「皇家騎士」特徵的卡片不需耗費消耗值即可登場。以此效果登場的數碼寶貝不會發揮【登場時】效果，在這個回合，獲得《速攻》。",
                "【主要】《延迟》（在放置的下个回合或之后，可丢弃此卡牌，并发动效果）\n・从我方养成区中的数码宝贝进化源中不支付费用登场1张拥有“皇家骑士”特征的卡牌。通过此效果登场的数码宝贝不发动【登场时】效果，本回合中，该数码宝贝获得《速攻》效果。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_draw_place_then_battle(ctx),
        }),
        Effect::staged(
            When::Main,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &DELAY_PLAY_RK_FROM_BREEDING_STAGES,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_place_in_battle(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static KING: CardDef = CardDef {
        number: "T-KING",
        name: "イグドラシル_7D6",
        card_type: CardType::DigiEgg,
        colors: &[Color::White],
        form: Form::InTraining,
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static RK: CardDef = CardDef {
        number: "T-RK",
        name: "Royalmon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        traits: &[crate::TypeTrait::ROYAL_KNIGHT],
        // an [On Play] that would gain memory — to prove it is SUPPRESSED.
        effects: &[Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::GainMemory {
                            player: ctx.controller,
                            delta: 5,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static SOMEDIG: CardDef = CardDef {
        number: "T-SOME",
        name: "Somemon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Main]: draw 1, place a hand Digimon under the breeding King Drasil, place the Option in battle.
    #[test]
    fn main_draws_places_under_king_then_battle() {
        let reg = Registry::new(vec![&CARD, &KING, &RK, &SOMEDIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 100;
        g.players[0].breeding.push(inst(5, &["T-KING"])); // a breeding King Drasil
        g.players[0].hand = vec!["BT13-110".into()];
        g.players[0].deck = vec!["T-SOME".into()];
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
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    assert_eq!(e.game().players[0].hand, ["T-SOME"]);
                    assert!(e.game().players[0].deck.is_empty());
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { options, .. } => {
                    let i = options.iter().position(|c| c == "T-SOME").unwrap_or(0);
                    e.answer_choice(Answer::Indices(vec![i]))
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![5])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        let king = c.players[0]
            .breeding
            .iter()
            .find(|i| i.iid == 5)
            .expect("king alive");
        assert!(
            king.stack().contains(&"T-SOME".to_string()),
            "the hand Digimon placed under the King Drasil"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT13-110")),
            "the Option placed in the battle area"
        );
    }

    // ＜Delay＞: play an RK from a breeding Digimon's under-cards for free, [On Play] suppressed + ＜Rush＞.
    #[test]
    fn delay_plays_rk_from_breeding_suppressed_with_rush() {
        let reg = Registry::new(vec![&CARD, &KING, &RK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 6;
        g.next_iid = 100;
        g.players[0]
            .battle
            .push(inst(1, &["BT13-110"]).with_effect_placement()); // the placed Option (prior turn)
        // a breeding Digimon (King Drasil top) with an RK under-card.
        g.players[0].breeding.push(inst(5, &["T-RK", "T-KING"]));
        let mem_before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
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
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the Option was trashed (＜Delay＞ cost)"
        );
        let played = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("T-RK"))
            .expect("the RK entered the battle area");
        assert!(
            crate::has_keyword(c, &reg, played.iid, Property::Rush),
            "the played RK gained ＜Rush＞"
        );
        assert_eq!(
            crate::memory_from(c, 0),
            mem_before,
            "the RK's [On Play] (+5 memory) was suppressed and the play was free"
        );
    }

    // [Security]: place this card in the battle area.
    #[test]
    fn security_places_in_battle() {
        let reg = Registry::new(vec![&CARD, &SOMEDIG]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 100;
        g.players[1].battle.push(inst(1, &["T-SOME"])); // p1 attacker
        g.players[0].security = vec!["BT13-110".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT13-110")),
            "the Option placed in the battle area from security"
        );
    }

    // §15-7-4: declining the ＜Delay＞ gate trashes nothing and plays nothing.
    #[test]
    fn declining_the_delay_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &KING, &RK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 6;
        g.next_iid = 100;
        g.players[0]
            .battle
            .push(inst(1, &["BT13-110"]).with_effect_placement());
        g.players[0].breeding.push(inst(5, &["T-RK", "T-KING"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the Option is still in the battle area"
        );
        assert_eq!(
            c.players[0]
                .breeding
                .iter()
                .find(|i| i.iid == 5)
                .map(|i| i.stack().len()),
            Some(2),
            "the [Royal Knight] under-card stayed put"
        );
        assert!(
            crate::legal_actions(c, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateMain { iid: 1 }),
            "declining is not an activation — the ＜Delay＞ is still declarable"
        );
    }
}
