//! BT23-025 MarineAngemon（マリンエンジェモン） — Digimon / Blue·Yellow / Lv.6 / DP 11000 / play 11 / Mega / Vaccine /
//!   [Fairy][CS].
//! Digivolve: Blue·Yellow Lv.5: Cost 3 (§4-24 two single-colour OR lines).
//!   [Special Digivolution Condition] [Digivolve] Lv.5 w/[CS] trait: Cost 3.
//! [Effect]
//!   {Hand} [Main] If you have a Digimon or Tamer with the [CS] trait, by paying 5 cost, give 3 of
//!     your opponent's Digimon ＜Security A. -1＞ until their turn ends. Then, place this card as the
//!     top security card.
//!   [On Play] [When Digivolving] Return 1 of your opponent's Digimon with the lowest level to the
//!     hand.
//! [Security]
//!   [Security] At the end of the battle, play this card without paying the cost. At turn end,
//!     delete this Digimon.
//! Q&A: Q5253 — the "then" (place on security) requires the "by" (pay 5) to have been paid.
//!   Q5254 — without a [CS] Digimon/Tamer the {Hand}[Main] can't even be declared (legality
//!   `condition`). Q5563 — the security-played Digimon IS deleted at the end of that turn.
//!   Q5564 — the end-of-turn deletion co-orders with other end-of-turn pendings, turn player's
//!   choice (engine `pending_eot_deletes` drain).
//!
//! - effect[0] `{Hand}[Main]` (M7 `Action::ActivateHandMain`, BT22-024/026 idiom): `condition` =
//!   a [CS] Digimon-or-Tamer on your field (Q5254); run re-checks it, then a §15-7 yes/no pay-gate →
//!   `Op::GainMemory(-5)` + a mandatory pick of min(3, n) opponent Digimon getting
//!   `Kw::SecurityAttack(-1)` "until their turn ends" (`until_their_turn_end`) + the activating hand
//!   card placed FACE DOWN as the TOP security card (`Op::PlaceHandCardOnSecurityTopFacedown`,
//!   §3-1-3-5 an effect placement is face down). Paying with 0 opponent Digimon still places
//!   (§1-3-2 do-what-you-can; Q5253 only conditions the "then" on the pay).
//! - effect[1]/[2] `[On Play]`/`[When Digivolving]`: mandatory bounce of 1 opponent LOWEST-level
//!   Digimon (BT22-026 mode-B idiom — min over printed levels, pick among the tied).
//! - effect[3] `[Security]`: O3 `Op::PlayThisSecurityCardEndOfBattle` + its rider
//!   `Op::DeleteThisSecurityCardAtEndOfTurn`. The play is deferred past the §13-1-8-3 battle, so it
//!   resolves after this effect has ended — there is no continuation the card could read the new iid
//!   in, and `game.next_iid` was a forecast: Q1774's play lock trashes the card instead, handing that
//!   number to the next Digimon that really entered. The rider names the play, and `security_check`
//!   schedules the end-of-turn delete against the instance it actually minted (none ⇒ nothing).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt23_025::PAY_GATE;
use crate::decision::prompt::catalog::bt23_025::RETURN_PICK;
use crate::decision::prompt::catalog::bt23_025::SECA_PICK;

/// Q5254 gate: a Digimon or Tamer with the [CS] trait on your field.
fn has_cs_digimon_or_tamer(ctx: &Ctx) -> bool {
    controls_field_card(ctx.game, ctx.registry, ctx.controller, |d| {
        (d.is_digimon() || d.is_tamer())
            && crate::card_query::catalog::bt23_025::TRAIT_EXACT_1.matches(&d)
    })
}

/// `{Hand}[Main]`: pay 5 → min(3, n) opponent Digimon get ＜Security A. -1＞ until their turn ends →
/// place this card face down as the top security card.
const HAND_MAIN_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if !has_cs_digimon_or_tamer(ctx) {
            return false; // Q5254: no [CS] Digimon/Tamer → no activation
        }
        let Some(_) = ctx.activating_hand_idx() else {
            return false;
        };
        // §15-7 "by paying 5 cost" — optional; declined = the [Main] resolves as nothing (Q5253).

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PAY_GATE),
        payment: CostPlan::One(CostPart::PayMemory { amount: 5 }),
        benefit: &EffectStage::Process(|ctx, _| {
            let Some(hand_index) = ctx.activating_hand_idx() else {
                return Ok(Outcome::Nothing);
            };
            let p = ctx.controller;

            let mut ops: Vec<Op> = Vec::new();
            // "give 3 of your opponent's Digimon ＜Security A. -1＞" — mandatory, do-what-you-can.
            let cands = ctx.all_digimons(Filter::opponent_digimon());
            let want = u8::try_from(cands.len().min(3)).unwrap_or(3);
            if want > 0 {
                let picked = ctx.pick_from_iids_prompt(cands, want, want, &SECA_PICK)?;
                if !picked.is_empty() {
                    ops.push(Op::GrantKeyword {
                        targets: picked,
                        keyword: Kw::SecurityAttack(-1),
                        duration: until_their_turn_end(ctx),
                    });
                }
            }
            // "Then, place this card as the top security card." — face down (§3-1-3-5), Q5253: only after
            // the pay (this whole branch is behind the pay-gate).
            ops.push(Op::PlaceHandCardOnSecurityTopFacedown {
                player: p,
                index: hand_index,
                bottom: false,
                face_up: false,
            });
            Ok(ops_or_nothing(ops))
        }),
    }),
};

/// `[On Play]`/`[When Digivolving]`: return 1 opponent lowest-level Digimon to the hand (mandatory).
fn return_lowest_level_to_hand(ctx: &Ctx) -> RunResult {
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
        return Ok(Outcome::Nothing);
    };
    let Some(t) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().min_level(lvl).max_level(lvl),
        false,
        &RETURN_PICK,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ReturnToHand { iid: t }]))
}

/// `[Security]`: play this card at the end of the battle, then delete it at turn end (Q5563).
fn security_play_then_delete(_ctx: &Ctx) -> RunResult {
    // "At turn end, delete this Digimon" — the one the deferred play creates, named as a
    // rider on that play rather than as an iid this effect cannot yet see. The play happens after
    // the §13-1-8-3 battle, i.e. after this effect ends, so `security_check` is the only place that
    // knows which instance (if any) it minted; a lock-trashed card (Q1774) schedules nothing.
    Ok(Outcome::Sequence(vec![
        Op::PlayThisSecurityCardEndOfBattle,
        Op::DeleteThisSecurityCardAtEndOfTurn,
    ]))
}

pub static CARD: CardDef = CardDef {
    number: "BT23-025",
    name: "マリンエンジェモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(5),
            cost: 3,
            traits: &["CS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::FAIRY, crate::TypeTrait::CS],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] Return 1 of your opponent's Digimon with the lowest level to the hand.",
                "【登場時】【進化時】最もLv.の低い相手のデジモン1体を手札に戻す。",
                "【登場時】【進化時】將對方1隻Lv.最低的數碼寶貝放回手牌。",
                "【登场时】【进化时】将对方1只Lv.数值最低的数码宝贝放回到其手牌中。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "{Hand} [Main]",
                "{手札}【メイン】",
                "｛手牌｝【主要】",
                "{手牌}【主要】",
            )),
            text: PromptText::new(
                "{Hand} [Main] If you have a Digimon or Tamer with the [CS] trait, by paying 5 cost, give 3 of your opponent's Digimon ＜Security A. -1＞ until their turn ends. Then, place this card as the top security card.",
                "{手札}【メイン】特徴に「CS」を持つ自分のデジモン/テイマーがいるなら、5コスト支払うことで、相手のターン終了まで、相手のデジモン3体に≪Sアタック-1≫を与える。その後、このカードをセキュリティの上に置く。",
                "｛手牌｝【主要】若場上存在我方擁有「CS」特徵的數碼寶貝/馴獸師，耗費消耗值5，在對方回合結束前，造成對方3隻數碼寶貝《S攻擊-1》。之後，將這張卡片放置在安全區上面。",
                "{手牌}【主要】若我方场上存在拥有“CS”特征的数码宝贝/驯兽师，则可支付5费用，直到对方的回合结束为止，给与对方的3只数码宝贝《安防攻击-1》效果。此后，将此卡牌置于安防区的最上方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-box",
            registrations: &[3],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] At the end of the battle, play this card without paying the cost. At turn end, delete this Digimon.",
                "【セキュリティ】バトル終了時、このカードをコストを支払わずに登場させる。ターン終了時、このデジモンを消滅させる。",
                "【安全區】對戰結束時，這張卡片不需耗費消耗值即可登場。此回合結束時，消滅此數碼寶貝。",
                "【安防】当战斗结束时，不支付费用登场此卡牌。当回合结束时，消灭此数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::staged_option_use(StagedProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: Some(EffectCondition::AtActivation(has_cs_digimon_or_tamer)),
            stages: &HAND_MAIN_STAGES,
        }),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| return_lowest_level_to_hand(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| return_lowest_level_to_hand(ctx),
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_play_then_delete(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static CS_TAMER: CardDef = CardDef {
        number: "T-CST",
        name: "CSTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::CS],
        ..CardDef::EMPTY
    };
    static OPP3: CardDef = CardDef {
        number: "T-OPP3",
        name: "Opp3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static OPP5: CardDef = CardDef {
        number: "T-OPP5",
        name: "Opp5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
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
                .any(|r| r.colors == [Color::Blue] && r.level == Some(5) && r.cost == 3)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Yellow] && r.level == Some(5) && r.cost == 3)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["CS"] && r.level == Some(5) && r.cost == 3)
        );
    }

    // {Hand}[Main]: pay 5, both opponent Digimon get ＜Security A. -1＞, the card tops your security.
    #[test]
    fn hand_main_pays_debuffs_and_places_on_security() {
        let reg = Registry::new(vec![&CARD, &CS_TAMER, &OPP3, &OPP5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT23-025".into()];
        g.players[0].battle.push(inst(1, &["T-CST"])); // the [CS] Tamer gate
        g.players[1].battle.push(inst(10, &["T-OPP3"]));
        g.players[1].battle.push(inst(11, &["T-OPP5"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateHandMain {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert_eq!(c.memory, 3, "paid 5 cost (8 -> 3)");
        for iid in [10, 11] {
            assert!(
                c.players[1]
                    .battle
                    .iter()
                    .find(|i| i.iid == iid)
                    .is_some_and(|i| {
                        i.buffs()
                            .iter()
                            .any(|b| b.kind == BuffKind::Keyword(Kw::SecurityAttack(-1)))
                    }),
                "opponent Digimon {iid} got ＜Security A. -1＞"
            );
        }
        assert!(
            c.players[0].hand.is_empty(),
            "the activating card left the hand"
        );
        let top = c.players[0].security.last().expect("a security card");
        assert_eq!(top.card, "BT23-025", "placed as the TOP security card");
        assert!(
            !top.faceup,
            "an effect placement into security is face down (§3-1-3-5)"
        );
    }

    // Q5254: without a [CS] Digimon/Tamer the {Hand}[Main] is not even offered.
    #[test]
    fn q5254_not_offered_without_cs() {
        let reg = Registry::new(vec![&CARD, &OPP3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT23-025".into()];
        g.players[1].battle.push(inst(10, &["T-OPP3"]));
        assert!(
            !crate::legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateHandMain {
                    player: 0,
                    hand_idx: 0
                }),
            "no [CS] Digimon/Tamer → the {{Hand}}[Main] can't be declared (Q5254)"
        );
    }

    // [On Play]: the LOWEST-level opponent Digimon is the forced bounce target.
    #[test]
    fn on_play_returns_lowest_level() {
        let reg = Registry::new(vec![&CARD, &OPP3, &OPP5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 12;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT23-025".into()];
        g.players[1].battle.push(inst(10, &["T-OPP3"])); // Lv.3 — the lowest
        g.players[1].battle.push(inst(11, &["T-OPP5"])); // Lv.5
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        let mut offered: Vec<crate::Iid> = Vec::new();
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    offered = options.clone();
                    e.answer_choice(Answer::Iids(options.first().copied().into_iter().collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(
            offered,
            vec![10],
            "only the lowest-level Digimon is a legal target"
        );
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().all(|i| i.iid != 10),
            "the Lv.3 left the field"
        );
        assert!(
            c.players[1].hand.iter().any(|h| h == "T-OPP3"),
            "returned to the hand"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the Lv.5 stayed"
        );
    }

    // [When Digivolving]: the identical lowest-level bounce, driven via Action::Digivolve.
    #[test]
    fn when_digivolving_returns_lowest_level() {
        static SRC5: CardDef = CardDef {
            number: "T-SRC5",
            name: "Src5mon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(5),
            dp: CardNumber::new(8000),
            play_cost: CardNumber::new(8),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC5, &OPP3, &OPP5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 12;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-SRC5"]));
        g.players[0].hand = vec!["BT23-025".into()];
        g.players[0].deck = vec!["T-SRC5".into(); 3]; // §8-1-3 digivolve draw
        g.players[1].battle.push(inst(10, &["T-OPP3"])); // Lv.3 — the lowest
        g.players[1].battle.push(inst(11, &["T-OPP5"])); // Lv.5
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
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.first().copied().into_iter().collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().all(|i| i.iid != 10),
            "the Lv.3 left the field"
        );
        assert!(
            c.players[1].hand.iter().any(|h| h == "T-OPP3"),
            "returned to the hand"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the Lv.5 stayed"
        );
    }

    // [Security]: at the end of the battle the card is played, and it is scheduled to be deleted
    // at the end of the turn (Q5563).
    #[test]
    fn security_plays_at_end_of_battle_and_schedules_deletion() {
        let reg = Registry::new(vec![&CARD, &OPP5]);
        let mut g = Game::new();
        g.turn = 1; // the opponent attacks into p0's security
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = -3;
        g.next_iid = 40;
        g.players[1].battle.push(inst(20, &["T-OPP5"]));
        g.players[0].security = vec!["BT23-025".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 20,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                // The [On Play] fires on the end-of-battle play — answer its forced pick.
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.first().copied().into_iter().collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        let played = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("BT23-025"))
            .expect("MarineAngemon played from security at the end of the battle");
        assert!(
            c.pending_eot_deletes.iter().any(|d| d.iid == played.iid),
            "the security-played Digimon is scheduled for the end-of-turn deletion (Q5563)"
        );
    }

    // Blocked step 1: with the §15-1-3 turn flag up, Q1774's rule applies — the revealed
    // card is placed in the trash instead of being played. There is no "this Digimon", so nothing is
    // scheduled for the end-of-turn deletion. The old forecast queued `next_iid` unconditionally,
    // and that number goes to whichever card really enters next this turn.
    #[test]
    fn a_blocked_security_play_schedules_no_deletion() {
        let reg = Registry::new(vec![&CARD, &OPP5]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = -3;
        g.next_iid = 40;
        g.cant_play_digimon_by_effect = Some(0); // §15-1-3: p0 can't effect-play a Digimon
        g.players[1].battle.push(inst(20, &["T-OPP5"]));
        g.players[0].security = vec!["BT23-025".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 20,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.first().copied().into_iter().collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "BT23-025"),
            "Q1774: the play lock sent the revealed card to the trash, got trash {:?}",
            c.players[0].trash
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT23-025")),
            "nothing entered the battle area"
        );
        assert!(
            c.pending_eot_deletes.is_empty(),
            "no Digimon was played, so no end-of-turn deletion was scheduled: {:?}",
            c.pending_eot_deletes
        );
    }
}
