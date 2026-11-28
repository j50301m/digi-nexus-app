//! EX9-045 Cernumon（ケルヌモン） — Green/Yellow/Blue Digimon, Lv.7, DP 15000, play cost 15, Mega, Holy Beast/WG,
//!   Data.
//! Digivolve (standard): Green/Yellow/Blue Lv.6: Cost 5.
//!   PLUS [Special Digivolution Condition] [DNA Digivolve] Green/yellow Lv.6 + blue/purple Lv.6: Cost 0
//!     (Digivolve unsuspended with the 2 specified Digimon stacked on top of each other).
//! Effect:
//!   ＜Alliance＞ ＜Blocker＞
//!   [When Digivolving] You may play 1 play cost 7 or lower [WG] trait Digimon card from your hand
//!     without paying the cost. Then, if DNA digivolving, you may return up to 2 of your opponent's
//!     Digimon to the bottom of the deck.
//!   [All Turns] [Once Per Turn] When any of your [WG] trait Digimon would leave the battle area other
//!     than in battle, you may play 1 play cost 7 or lower [WG] trait Digimon card from your hand
//!     without paying the cost.
//! [Inherited] (none — a Lv.7 Mega prints no inherited box)
//! [Security] (none)

use crate::card_query::catalog::ex9_045 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex9_045::PLAY_GATE;
use crate::decision::prompt::catalog::ex9_045::RETURN_PICK;

/// The play accept: a play-cost-≤7 [WG]-trait Digimon card.
fn is_le7_wg_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.is_play_cost_at_most(7)
        && crate::card_query::catalog::ex9_045::PRINTED_1.matches(&d)
}

/// `[When Digivolving]`: play 1 ≤7 [WG] from hand free; then IF DNA digivolving, return up to 2
/// opponent Digimon to the deck bottom.
fn when_digivolving(ctx: &ActivationCtx) -> RunResult {
    // (1) OPTIONAL "you may play 1 play-cost-≤7 [WG] Digimon from your hand free".
    if let Some(play) =
        pick_free_play_from_zones_gated(ctx, &[Zone::Hand], is_le7_wg_digimon, &PLAY_GATE)?
    {
        return Ok(Outcome::then_sequence(vec![play], |ctx, _| {
            return_dna_opponents(ctx)
        }));
    }
    return_dna_opponents(ctx)
}

fn return_dna_opponents(ctx: &Ctx) -> RunResult {
    let mut ops: Vec<Op> = Vec::new();
    // (2) "Then, if DNA digivolving, you may return up to 2 of your opponent's Digimon to the bottom of
    // the deck." Only when this digivolve was a DNA digivolution.
    let is_dna = matches!(ctx.event.clone(), Event::Digivolved { dna: true, .. });
    if is_dna {
        let opp = ctx.all_digimons(Filter::opponent_digimon());
        if !opp.is_empty() {
            // "up to 2" mass pick — no yes/no gate (decision-UX: label the pick, min 0).
            let picked = ctx.pick_from_iids_prompt(opp, 0, 2, &RETURN_PICK)?;
            let batch_targets = picked;
            ops.extend(
                Simultaneous::ReturnToDeck {
                    targets: batch_targets,
                    top: false,
                }
                .into_ops(),
            );
        }
    }
    if ops.is_empty() {
        Ok(Outcome::Nothing)
    } else {
        Ok(Outcome::Sequence(ops))
    }
}

/// `[All Turns][Once Per Turn]` board-wide leave observer: when any of YOUR [WG] Digimon would leave the
/// battle area OTHER THAN IN BATTLE, you may play 1 ≤7 [WG] Digimon from your hand free. Ops only
/// (never prevents — the M7 board sweep discards `Prevent`).
fn any_wg_would_leave(ctx: &ActivationCtx) -> RunResult {
    let Event::WouldLeaveBoard { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members.iter().any(|m| {
        (!m.battle)
            && m.facts.as_ref().is_some_and(|d| {
                d.owner == ctx.controller && (d.is_digimon && d.matches_trait(&query::PRINTED_1))
            })
    }) {
        return Ok(Outcome::Nothing);
    }
    play_one_card_from_zones_gated(ctx, &[Zone::Hand], is_le7_wg_digimon, &PLAY_GATE)
}

pub static CARD: CardDef = CardDef {
    number: "EX9-045",
    name: "ケルヌモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Yellow, Color::Blue],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(7),
    dp: CardNumber::new(15000),
    play_cost: CardNumber::new(15),
    digivolve: &[
        // §4-24: the printed Green/Yellow/Blue Lv.6 standard line = three single-colour OR lines
        // (cost 5). A source Lv.6 Digimon of ANY of the three colours satisfies it.
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(6),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(6),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(6),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
    ],
    // [DNA Digivolve] {Green,Yellow} Lv.6 + {Blue,Purple} Lv.6: Cost 0. A `DnaSourceSpec.color` is a
    // single colour, so the colour-set pair is enumerated as the 4 left×right colour combos (the engine
    // ORs across the slice and tries both orderings per req).
    dna: &[
        DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Green),
                level: Some(6),
            },
            right: DnaSourceSpec {
                color: Some(Color::Blue),
                level: Some(6),
            },
            cost: 0,
        },
        DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Green),
                level: Some(6),
            },
            right: DnaSourceSpec {
                color: Some(Color::Purple),
                level: Some(6),
            },
            cost: 0,
        },
        DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Yellow),
                level: Some(6),
            },
            right: DnaSourceSpec {
                color: Some(Color::Blue),
                level: Some(6),
            },
            cost: 0,
        },
        DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Yellow),
                level: Some(6),
            },
            right: DnaSourceSpec {
                color: Some(Color::Purple),
                level: Some(6),
            },
            cost: 0,
        },
    ],
    traits: &[crate::TypeTrait::HOLY_BEAST, crate::TypeTrait::WG],
    properties: &[Property::Alliance, Property::Blocker],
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
                "[When Digivolving] You may play 1 play cost 7 or lower [WG] trait Digimon card from your hand without paying the cost. Then, if DNA digivolving, you may return up to 2 of your opponent's Digimon to the bottom of the deck.",
                "【進化時】自分の手札から、特徴に「WG」を持つ登場コスト7以下のデジモンカード1枚をコストを支払わずに登場できる。その後、ジョグレス進化していたなら、相手のデジモン2体までをデッキの下に戻せる。",
                "【進化時】從我方手牌中，1張擁有「WG」特徵登場消耗值7以下的數碼寶貝卡不需耗費消耗值即可登場。之後，若進行合體進化，可將對方至多2隻數碼寶貝放回卡組下面。",
                "【进化时】可以从我方的手牌中，不支付费用登场1张拥有“WG”特征且登场费用不高于7的数码宝贝卡牌。此后，若进行了合步进化，则可以将对方的最多2只数码宝贝放回到其卡组最下方。",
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
                "[All Turns] [Once Per Turn] When any of your [WG] trait Digimon would leave the battle area other than in battle, you may play 1 play cost 7 or lower [WG] trait Digimon card from your hand without paying the cost.",
                "【お互いのターン】[ターンに1回]特徴に「WG」を持つ自分のデジモンがバトル以外でバトルエリアを離れるとき、自分の手札から、特徴に「WG」を持つ登場コスト7以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【雙方回合】［每回合1次］我方擁有「WG」特徵的數碼寶貝因對戰以外的原因離開戰鬥區時，從我方手牌中，1張擁有「WG」特徵登場消耗值7以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【双方的回合】[每回合1次]当我方拥有“WG”特征的数码宝贝因战斗以外的方式将要离开战斗区时，可以从我方的手牌中，不支付费用登场1张拥有“WG”特征且登场费用不高于7的数码宝贝卡牌。",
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
        // [All Turns][OPT] board-wide leave observer for OTHER instances' leaves.
        Effect::new(
            When::WouldLeaveBoard,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| any_wg_would_leave(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A play-cost-≤7 [WG] Digimon hand card (the free-play candidate).
    static WG7: CardDef = CardDef {
        number: "T-WG7",
        name: "Wgsevenmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::WG],
        ..CardDef::EMPTY
    };
    // A play-cost-8 [WG] Digimon (over the cost cap → NOT a candidate).
    static WG8: CardDef = CardDef {
        number: "T-WG8",
        name: "Wgeightmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(8),
        traits: &[crate::TypeTrait::WG],
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    // A green Lv.6 source (for the DNA lines).
    static G6: CardDef = CardDef {
        number: "T-G6",
        name: "Greensixmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    // A purple Lv.6 source.
    static P6: CardDef = CardDef {
        number: "T-P6",
        name: "Purplesixmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn printed_shape() {
        assert_eq!(CARD.level, 7);
        assert_eq!(CARD.dp, 15000);
        assert_eq!(CARD.colors, &[Color::Green, Color::Yellow, Color::Blue]);
        assert!(CARD.properties.contains(&Property::Alliance));
        assert!(CARD.properties.contains(&Property::Blocker));
        // Printed standard line = three single-colour Lv.6 OR lines (cost 5).
        assert_eq!(CARD.digivolve.len(), 3);
        assert!(
            CARD.digivolve
                .iter()
                .all(|r| r.level == Some(6) && r.cost == 5 && r.colors.len() == 1)
        );
        // Colour-set DNA enumerated as 4 combos: {Green,Yellow}×{Blue,Purple}, each Lv.6 cost 0.
        assert_eq!(CARD.dna.len(), 4);
        assert!(
            CARD.dna
                .iter()
                .all(|r| r.cost == 0 && r.left.level == Some(6) && r.right.level == Some(6))
        );
        let left_colors: Vec<_> = CARD.dna.iter().filter_map(|r| r.left.color).collect();
        let right_colors: Vec<_> = CARD.dna.iter().filter_map(|r| r.right.color).collect();
        assert!(left_colors.contains(&Color::Green) && left_colors.contains(&Color::Yellow));
        assert!(right_colors.contains(&Color::Blue) && right_colors.contains(&Color::Purple));
        assert!(
            CARD.effects
                .iter()
                .any(|e| e.when == When::WouldLeaveBoard && (e.uses_per_turn == 1))
        );
        assert!(
            CARD.effects
                .iter()
                .any(|e| e.when == When::WouldLeaveBoard && (e.uses_per_turn == 1))
        );
        assert!(is_le7_wg_digimon(LiveCard::loose(&WG7)));
        assert!(
            !is_le7_wg_digimon(LiveCard::loose(&WG8)),
            "play cost 8 is over the cap"
        );
    }

    /// A blue Lv.6 source for the {Green,Yellow}×{Blue,Purple} DNA line.
    static B6: CardDef = CardDef {
        number: "T-B6",
        name: "Bluesixmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &WG7, &WG8, &OPP, &G6, &P6, &B6])
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 6;
        g.next_iid = 40;
        // The DNA digivolve draw.
        g.players[0].deck = vec!["T-OPP".into()];
        g
    }

    /// p0's two DNA sources: a green Lv.6 and a purple Lv.6 (the cost-0 line).
    fn with_dna_sources(g: &mut Game) {
        g.players[0].battle.push(inst(1, &["T-G6"]));
        g.players[0].battle.push(inst(2, &["T-P6"]));
    }

    // [When Digivolving] via a DNA digivolve: play a ≤7 [WG] from hand free, THEN (dna) return up to
    // 2 opponent Digimon to the deck bottom.
    #[test]
    fn dna_digivolving_plays_wg_then_returns_two() {
        let reg = registry();
        let mut g = base_game();
        with_dna_sources(&mut g);
        g.players[0].hand = vec!["EX9-045".into(), "T-WG7".into(), "T-WG8".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        g.players[1].battle.push(inst(11, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        act_scripted_with_placement_order(
            &mut e,
            Action::DnaDigivolve {
                player: 0,
                hand_idx: 0,
                sources: [1, 2],
            },
            &[
                Answer::Indices(vec![0]),   // the play-from-hand gate
                Answer::Indices(vec![0]),   // WG7 — the lone ≤7 [WG] candidate (WG8 costs 8)
                Answer::Iids(vec![10, 11]), // return both opponents to the deck bottom
            ],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-WG7")),
            "the ≤7 [WG] card entered play"
        );
        assert!(
            c.players[1].battle.is_empty(),
            "both opponents were returned"
        );
        assert_eq!(
            c.players[1].deck.iter().filter(|x| *x == "T-OPP").count(),
            2,
            "they went to the deck"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-WG8"),
            "the play-cost-8 [WG] was never a candidate"
        );
    }

    // [When Digivolving] via a NON-DNA digivolve (the printed Green-Lv.6 line): the play half still
    // runs, but the "if DNA digivolving" return half is skipped — an unscripted pick would fail here.
    #[test]
    fn non_dna_digivolving_skips_the_return() {
        let reg = registry();
        let mut g = base_game();
        g.memory = 9;
        g.players[0].battle.push(inst(1, &["T-G6"]));
        g.players[0].hand = vec!["EX9-045".into(), "T-WG7".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-WG7"))
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "nothing was returned on a non-DNA digivolve"
        );
    }

    // [All Turns] observer (`When::WouldLeaveBoard`): p0's DNA return bounces p1's OTHER [WG] Digimon, so
    // p1's own Cernumon — the bystander observer — gets to free-play a ≤7 [WG] from p1's hand.
    // p0 holds no ≤7 [WG] card, so p0's own play half is never even offered.
    #[test]
    fn other_wg_leaving_lets_the_observer_free_play() {
        let reg = registry();
        let mut g = base_game();
        with_dna_sources(&mut g);
        g.players[0].hand = vec!["EX9-045".into(), "T-WG8".into()];
        g.players[1].battle.push(inst(10, &["EX9-045"])); // the observer
        g.players[1].battle.push(inst(11, &["T-WG7"])); // the [WG] leaver
        g.players[1].hand = vec!["T-WG7".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::DnaDigivolve {
                player: 0,
                hand_idx: 0,
                sources: [1, 2],
            },
            &[
                Answer::Iids(vec![11]), // return only the plain [WG] Digimon
                Answer::Optional(Some(Box::new(Answer::Indices(vec![0])))), // p1 free-plays its ≤7 [WG]
            ],
        );
        let c = e.committed();
        assert!(c.players[1].hand.is_empty(), "p1 played its hand card free");
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .filter(|i| i.stack_top().map(String::as_str) == Some("T-WG7"))
                .count(),
            1,
            "the returned one left and the free-played one arrived"
        );
        assert!(c.players[1].deck.iter().any(|x| x == "T-WG7"));
        assert_eq!(c.memory, 6, "the DNA line costs 0");
    }

    // The `When::WouldLeaveSelf` half of the same box: Cernumon itself carries [WG], so its OWN
    // non-battle leave offers the free play.
    #[test]
    fn own_non_battle_leave_lets_it_free_play() {
        let reg = registry();
        let mut g = base_game();
        with_dna_sources(&mut g);
        g.players[0].hand = vec!["EX9-045".into(), "T-WG8".into()];
        g.players[1].battle.push(inst(10, &["EX9-045"])); // the leaver AND the observer
        g.players[1].hand = vec!["T-WG7".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::DnaDigivolve {
                player: 0,
                hand_idx: 0,
                sources: [1, 2],
            },
            &[
                Answer::Iids(vec![10]),
                Answer::Optional(Some(Box::new(Answer::Indices(vec![0])))),
            ],
        );
        let c = e.committed();
        assert!(c.players[1].deck.iter().any(|x| x == "EX9-045"));
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .map(|i| i.stack_top().cloned().unwrap_or_default())
                .collect::<Vec<_>>(),
            vec!["T-WG7".to_string()],
            "only the freshly free-played [WG] is left"
        );
    }

    #[test]
    fn declining_own_leave_is_not_asked_again() {
        let reg = registry();
        let mut g = base_game();
        with_dna_sources(&mut g);
        g.players[0].hand = vec!["EX9-045".into(), "T-WG8".into()];
        g.players[1].battle.push(inst(10, &["EX9-045"])); // the leaver AND the observer
        g.players[1].hand = vec!["T-WG7".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::DnaDigivolve {
                player: 0,
                hand_idx: 0,
                sources: [1, 2],
            },
            &[Answer::Iids(vec![10]), Answer::Bool(false)],
        );
        let c = e.committed();
        assert_eq!(c.players[1].hand, vec!["T-WG7".to_string()]);
        assert!(c.players[1].battle.is_empty());
        assert!(c.players[1].deck.iter().any(|c| c == "EX9-045"));
    }

    // A BATTLE leave is outside "other than in battle": p1's blocking Cernumon dies in battle and
    // the observer stays silent (an unscripted gate would fail this test).
    #[test]
    fn battle_leave_is_not_covered() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-G6"])); // 11000
        let mut victim = inst(10, &["T-WG7"]); // 7000
        victim.suspended = true; // §11-2: only a suspended Digimon can be attacked
        g.players[1].battle.push(victim);
        g.players[1].hand = vec!["T-WG7".into()];
        g.players[1].battle.push(inst(11, &["EX9-045"])); // the observer bystander
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10),
            },
            &[Answer::Iids(vec![])], // ＜Blocker＞ Cernumon declines to block
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the defender lost the battle"
        );
        assert_eq!(
            c.players[1].hand,
            vec!["T-WG7".to_string()],
            "a battle leave never offers the free play"
        );
    }

    // The other half of the same guard: "any of your [WG] Digimon". Same non-battle leave, same
    // observer, same ≤7 [WG] card waiting in p1's hand — only the LEAVER's traits differ from
    // `other_wg_leaving_lets_the_observer_free_play`, so the silence here is the trait check and
    // nothing else. (The observer Cernumon itself carries [WG]; it just isn't the one leaving.)
    #[test]
    fn non_wg_leaver_is_not_covered() {
        let reg = registry();
        let mut g = base_game();
        with_dna_sources(&mut g);
        g.players[0].hand = vec!["EX9-045".into(), "T-WG8".into()];
        g.players[1].battle.push(inst(10, &["EX9-045"])); // the observer
        g.players[1].battle.push(inst(11, &["T-OPP"])); // a NON-[WG] leaver
        g.players[1].hand = vec!["T-WG7".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::DnaDigivolve {
                player: 0,
                hand_idx: 0,
                sources: [1, 2],
            },
            &[Answer::Iids(vec![11])], // return only the non-[WG] Digimon
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "the non-[WG] Digimon really did leave the battle area"
        );
        assert_eq!(
            c.players[1].hand,
            vec!["T-WG7".to_string()],
            "and the observer stayed asleep — its hand card was never offered"
        );
    }
    #[test]
    fn other_and_self_leave_share_one_use_per_turn() {
        static RETURNER: CardDef = CardDef {
            number: "T-RETURN-TWO",
            name: "Returner",
            card_type: CardType::Tamer,
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::then_sequence(
                            vec![crate::OpData::ReturnToDeckBottom {
                                iid: ctx.game.test_reference(11),
                                top: false,
                            }],
                            |ctx, _| {
                                Ok(crate::OutcomeData::Sequence(vec![
                                    crate::OpData::ReturnToDeckBottom {
                                        iid: ctx.game.test_reference(10),
                                        top: false,
                                    },
                                ]))
                            },
                        ))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &WG7, &RETURNER]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(9, &[RETURNER.number]));
        g.players[1].battle.push(inst(10, &[CARD.number]));
        g.players[1].battle.push(inst(11, &[WG7.number]));
        g.players[1].hand = vec![WG7.number.into(); 2];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::ActivateMain { iid: 9 },
            &[Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))],
        );
        let g = e.committed();
        assert_eq!(g.players[1].hand, vec![WG7.number.to_string()]);
        assert_eq!(g.players[1].battle.len(), 1);
        assert_eq!(g.players[1].battle[0].stack(), &[WG7.number.to_string()]);
        assert_eq!(g.players[1].deck.len(), 2);
    }
}
