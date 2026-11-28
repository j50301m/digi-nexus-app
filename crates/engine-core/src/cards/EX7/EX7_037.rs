//! EX7-037 Tlalocmon（トラロックモン） — Green·Yellow·Black Digimon, Lv.7, DP 15000, play cost 15, Mega, Data,
//!   [Mineral]/[NSp].
//! Digivolve: Green/Yellow/Black Lv.6: Cost 6 (§4-24 tri-colour = THREE single-colour OR lines).
//! [Special Digivolution Condition] [DNA Digivolve] Green/yellow Lv.6 + black/blue Lv.6: Cost 0
//! [Effect]
//!   [When Digivolving] You may play 1 play cost 7 or lower Digimon card with the [NSp] trait from
//!     your hand without paying the cost. If DNA digivolving, you may instead play up to 2 such
//!     Digimon cards with different colors from your hand without paying the cost.
//!   [When Digivolving] [When Attacking] [Once Per Turn] 1 of your opponent's Digimon gets -7000 DP
//!     for the turn for each of your Digimon.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q3850 — the DNA line allows a level-6 green OR yellow Digimon plus a level-6 black OR blue
//!   Digimon (one of each half). Modeled as the 4 colour-pair `DnaReq` lines (the matcher tries both
//!   left/right orderings, so {green,yellow} × {black,blue} enumerates every legal pair).
//!
//! - digivolve: the printed tri-colour Green/Yellow/Black Lv.6 cost 6 = three single-colour OR lines.
//!
//! - dna: [DNA Digivolve] "Green/yellow Lv.6 + black/blue Lv.6: Cost 0" — since `DnaSourceSpec.color`
//!   is a single colour, the two colour-OR halves expand to 4 `DnaReq` lines (green|yellow ×
//!   black|blue), each Lv.6 + Lv.6, cost 0.
//!
//! References: Q6099, §4-25.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex7_037::DEBUFF_PICK;
use crate::decision::prompt::catalog::ex7_037::PLAY_DNA_GATE;
use crate::decision::prompt::catalog::ex7_037::PLAY_PICK;

/// A play cost 7 or lower [NSp] trait Digimon card.
fn nsp_le7_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.is_play_cost_at_most(7)
        && crate::card_query::catalog::ex7_037::TRAIT_EXACT_1.matches(&d)
}

/// A `Op::PlayCardFromZone` playing hand card `index` for free.
fn play_hand_free(player: Pid, index: usize) -> Op {
    Op::PlayCardFromZone {
        payment: Payment::WithoutPaying,
        player,
        zone: Zone::Hand,
        index,
        trigger_on_play: true,
        then_grant: None,
        enters_suspended: false,
    }
}

/// `[When Digivolving]`: play 1 ≤7-cost [NSp] Digimon free; if DNA digivolving, instead up to 2 with
/// different colours.
fn when_digivolving_play(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(nsp_le7_digimon))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let is_dna = matches!(ctx.event.clone(), Event::Digivolved { dna: true, .. });
    if is_dna {
        return ctx
            .activate_selection(&PLAY_DNA_GATE, |ctx| {
                let options = cands.iter().map(|(_, card)| card.clone()).collect();
                let selected = ctx.for_play(
                    ctx.controller,
                    CardZone::Hand,
                    ctx.pick_cards_distinct_colors_prompt(
                        options,
                        (1, 2),
                        CardZone::Hand,
                        &PLAY_DNA_GATE,
                    ),
                )?;
                let mut indices: Vec<_> = selected
                    .into_iter()
                    .filter_map(|index| cands.get(index).map(|(index, _)| *index))
                    .collect();
                indices.sort_unstable_by(|a, b| b.cmp(a));
                Ok(Outcome::Sequence(
                    indices
                        .into_iter()
                        .map(|index| play_hand_free(p, index))
                        .collect(),
                ))
            })
            .map(|selected| selected.unwrap_or(Outcome::Nothing));
    }
    // Non-DNA: play 1 (labeled yes/no gate → mandatory pick).
    let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
    let Some((index, _)) = ctx
        .for_play(
            ctx.controller,
            CardZone::Hand,
            ctx.pick_from_cards_prompt(opts, 0, 1, &PLAY_PICK),
        )?
        .first()
        .and_then(|&j| cands.get(j).cloned())
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![play_hand_free(p, index)]))
}

/// `[When Digivolving]`/`[When Attacking][Once Per Turn]`: 1 opponent Digimon gets -7000 DP × (count
/// of your field Digimon) for the turn.
fn debuff_per_your_digimon(ctx: &Ctx) -> RunResult {
    let count = ctx.all_digimons(Filter::your_digimon()).len() as i32;
    if count == 0 {
        return Ok(Outcome::Nothing);
    }
    let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid: target,
        delta: -7000 * count,
        duration: Duration::ThisTurn,
    }]))
}

/// One green|yellow × black|blue Lv.6 DNA line (cost 0).
const fn dna_line(a: Color, b: Color) -> DnaReq {
    DnaReq {
        left: DnaSourceSpec {
            color: Some(a),
            level: Some(6),
        },
        right: DnaSourceSpec {
            color: Some(b),
            level: Some(6),
        },
        cost: 0,
    }
}

pub static CARD: CardDef = CardDef {
    number: "EX7-037",
    name: "トラロックモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Yellow, Color::Black],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(7),
    dp: CardNumber::new(15000),
    play_cost: CardNumber::new(15),
    // §4-24 tri-colour Green/Yellow/Black Lv.6 cost 6 = three single-colour OR lines.
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(6),
            cost: 6,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(6),
            cost: 6,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(6),
            cost: 6,
            ..DigivolveReq::EMPTY
        },
    ],
    // [DNA Digivolve] Green/yellow Lv.6 + black/blue Lv.6: Cost 0 (Q3850 — one of each half).
    dna: &[
        dna_line(Color::Green, Color::Black),
        dna_line(Color::Green, Color::Blue),
        dna_line(Color::Yellow, Color::Black),
        dna_line(Color::Yellow, Color::Blue),
    ],
    traits: &[crate::TypeTrait::MINERAL, crate::TypeTrait::NSP],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving] [When Attacking] [Once Per Turn]",
                "【進化時】【アタック時】[ターンに1回]",
                "【進化時】【攻擊時】［每回合1次］",
                "【进化时】【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Digivolving] [When Attacking] [Once Per Turn] 1 of your opponent's Digimon gets -7000 DP for the turn for each of your Digimon.",
                "【進化時】【アタック時】[ターンに1回]ターン終了まで、相手のデジモン1体を自分のデジモン1体ごとに、DP-7000。",
                "【進化時】【攻擊時】［每回合1次］在回合結束前，我方每有1隻數碼寶貝，對方1隻數碼寶貝的DP值-7000。",
                "【进化时】【攻击时】[每回合1次]直到回合结束为止，我方的场上每存在1只数码宝贝，对方1只数码宝贝的DP-7000。",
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
                "[When Digivolving] You may play 1 play cost 7 or lower Digimon card with the [NSp] trait from your hand without paying the cost. If DNA digivolving, you may instead play up to 2 such Digimon cards with different colors from your hand without paying the cost.",
                "【進化時】自分の手札から、特徴に「NSp」を持つ登場コスト7以下のデジモンカード1枚をコストを支払わずに登場できる。ジョグレス進化していたなら、代わりに自分の手札から、特徴に「NSp」を持つ色の異なる登場コスト7以下のデジモンカード2枚までをコストを支払わずに登場できる。",
                "【進化時】從我方手牌中，1張擁有「NSp」特徵登場消耗值7以下的數碼寶貝卡不需耗費消耗值即可登場。若進行合體進化，則替換成從我方手牌中，至多2張擁有「NSp」特徵不同顏色登場消耗值7以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【进化时】可以从我方的手牌中，不支付费用登场1张拥有“NSp”特征且登场费用不高于7的数码宝贝卡牌。若进行了合步进化，则可以改为从我方的手牌中，不支付费用登场最多2张拥有“NSp”特征且登场费用不高于7的颜色不同的数码宝贝卡牌。",
            ),
        },
    ],
    effects: {
        static BOX_0: EffectBox = EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| debuff_per_your_digimon(ctx),
        };
        &[
            Effect::new(
                When::WhenDigivolving,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| when_digivolving_play(ctx),
                },
            ),
            BOX_0.at(When::WhenDigivolving),
            BOX_0.at(When::WhenAttacking),
        ]
    },
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static NSP_GREEN: CardDef = CardDef {
        number: "T-NG",
        name: "NspGreenmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::NSP],
        ..CardDef::EMPTY
    };
    static NSP_YELLOW: CardDef = CardDef {
        number: "T-NY",
        name: "NspYellowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(6),
        traits: &[crate::TypeTrait::NSP],
        ..CardDef::EMPTY
    };
    // A [NSp] card OVER the play-cost line — never offered.
    static NSP_BIG: CardDef = CardDef {
        number: "T-NB",
        name: "NspBigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        traits: &[crate::TypeTrait::NSP],
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 60;
        g
    }

    // Non-DNA [When Digivolving]: play exactly 1 ≤7-cost [NSp] Digimon free.
    /// A green Lv.6 — the printed cost-6 line and the green half of a DNA pair.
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
    /// A black Lv.6 — the black half of a DNA pair.
    static K6: CardDef = CardDef {
        number: "T-K6",
        name: "Blacksixmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    /// A big enough opponent body to still be standing after the debuff, so the exact DP is readable
    /// (a Digimon reduced to 0 DP is deleted by the §17 rule check and has no DP to read).
    static BIG_FOE: CardDef = CardDef {
        number: "T-BFOE",
        name: "Bigfoemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(7),
        dp: CardNumber::new(20000),
        play_cost: CardNumber::new(15),
        ..CardDef::EMPTY
    };
    /// An Option in security: it checks without opening a §13-1-8-3 battle.
    static SEC_OPT: CardDef = CardDef {
        number: "T-SOPT",
        name: "Secopt",
        card_type: CardType::Option,
        colors: &[Color::Green],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn registry() -> Registry {
        Registry::new(vec![
            &CARD,
            &NSP_GREEN,
            &NSP_YELLOW,
            &NSP_BIG,
            &FOE,
            &BIG_FOE,
            &G6,
            &K6,
            &SEC_OPT,
        ])
    }

    // Non-DNA [When Digivolving]: play ONE ≤7 [NSp] Digimon free; the ≥8-cost one is not a
    // candidate. The second box then debuffs an opponent by -7000 per YOUR Digimon.
    #[test]
    fn non_dna_plays_one_nsp() {
        let reg = registry();
        let mut g = base_game();
        g.memory = 10;
        g.players[0].battle.push(inst(1, &["T-G6"]));
        g.players[0].hand = vec!["EX7-037".into(), "T-NG".into(), "T-NB".into()];
        g.players[0].deck = vec!["T-FOE".into()]; // §8-1-3 digivolve draw
        g.players[1].battle.push(inst(20, &["T-BFOE"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[
                Answer::Number(2),
                Answer::Bool(true),       // the play gate
                Answer::Indices(vec![0]), // T-NG, the only ≤7 [NSp] candidate
                Answer::Iids(vec![20]),   // the debuff target
            ],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-NG")),
            "the ≤7 [NSp] Digimon entered play free"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-NB"),
            "the play-cost-8 [NSp] was never a candidate"
        );
        // 2 of your Digimon on the board when the debuff resolved ⇒ -14000 on a 20000 DP body.
        assert_eq!(crate::effective_dp(c, &reg, 20), 6000);
    }

    // DNA [When Digivolving]: the same box instead plays UP TO 2, and the second must have a
    // DIFFERENT colour from the first.
    #[test]
    fn dna_plays_two_different_colors() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-G6"]));
        g.players[0].battle.push(inst(2, &["T-K6"]));
        g.players[0].hand = vec![
            "EX7-037".into(),
            "T-NG".into(), // green
            "T-NY".into(), // yellow — a legal SECOND pick
        ];
        g.players[0].deck = vec!["T-FOE".into()];
        g.players[1].battle.push(inst(20, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::DnaDigivolve {
                player: 0,
                hand_idx: 0,
                sources: [1, 2],
            },
            &[
                Answer::Number(2),
                Answer::Optional(Some(Box::new(Answer::Indices(vec![0, 1])))), // Both distinct-color cards in one choice.
                Answer::Iids(vec![20]),                                        // the debuff target
            ],
        );
        let c = e.committed();
        let tops: Vec<&str> = c.players[0]
            .battle
            .iter()
            .filter_map(|i| i.stack_top().map(String::as_str))
            .collect();
        assert!(tops.contains(&"T-NG") && tops.contains(&"T-NY"), "{tops:?}");
        assert_eq!(c.memory, 8, "the DNA line costs 0 and both plays were free");
    }

    /// A green/yellow dual-colour [NSp] card — shares green with T-NG yet can reference yellow.
    static NSP_GY: CardDef = CardDef {
        number: "T-NGY",
        name: "NspGreenYellowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green, Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::NSP],
        ..CardDef::EMPTY
    };

    // §4-25/Q6099 discriminator: after a MONO-green first pick, a green/yellow dual sharing that
    // green must still be offered (the dual references yellow) — a pair is illegal only when both
    // cards are mono-colour of the same colour, never because the colour-sets overlap.
    #[test]
    fn dna_second_pick_allows_dual_sharing_first_color() {
        let reg = Registry::new(vec![&CARD, &NSP_GREEN, &NSP_GY, &FOE, &G6, &K6]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-G6"]));
        g.players[0].battle.push(inst(2, &["T-K6"]));
        g.players[0].hand = vec![
            "EX7-037".into(),
            "T-NG".into(),  // mono green
            "T-NGY".into(), // green/yellow — overlaps the first pick's green
        ];
        g.players[0].deck = vec!["T-FOE".into()];
        g.players[1].battle.push(inst(20, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::DnaDigivolve {
                player: 0,
                hand_idx: 0,
                sources: [1, 2],
            },
            &[
                Answer::Number(2),
                Answer::Optional(Some(Box::new(Answer::Indices(vec![0, 1])))), // Both distinct-color cards in one choice.
                Answer::Iids(vec![20]),                                        // the debuff target
            ],
        );
        let c = e.committed();
        let tops: Vec<&str> = c.players[0]
            .battle
            .iter()
            .filter_map(|i| i.stack_top().map(String::as_str))
            .collect();
        assert!(
            tops.contains(&"T-NG") && tops.contains(&"T-NGY"),
            "{tops:?}"
        );
    }

    // DNA with only SAME-colour candidates: the second pick has no legal option, so it is never
    // raised and only one card is played.
    #[test]
    fn dna_same_color_only_plays_one() {
        static NSP_GREEN2: CardDef = CardDef {
            number: "T-NG2",
            name: "NspGreen2mon",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(5),
            traits: &[crate::TypeTrait::NSP],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![
            &CARD,
            &NSP_GREEN,
            &NSP_GREEN2,
            &NSP_YELLOW,
            &NSP_BIG,
            &FOE,
            &G6,
            &K6,
            &SEC_OPT,
        ]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-G6"]));
        g.players[0].battle.push(inst(2, &["T-K6"]));
        g.players[0].hand = vec!["EX7-037".into(), "T-NG".into(), "T-NG2".into()];
        g.players[0].deck = vec!["T-FOE".into()];
        g.players[1].battle.push(inst(20, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::DnaDigivolve {
                player: 0,
                hand_idx: 0,
                sources: [1, 2],
            },
            &[
                Answer::Number(2),
                Answer::Optional(Some(Box::new(Answer::Indices(vec![0])))),
                Answer::Iids(vec![20]),
            ],
        );
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-NG2"),
            "the same-colour card stayed in hand"
        );
    }

    // [When Attacking] drives the SAME once-per-turn debuff box: -7000 per Digimon you control.
    #[test]
    fn when_attacking_debuff_scales_with_your_digimon_count() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX7-037"]));
        g.players[0].battle.push(inst(2, &["T-G6"]));
        g.players[0].battle.push(inst(3, &["T-K6"]));
        g.players[1].battle.push(inst(20, &["T-FOE"]));
        g.players[1].security = vec!["T-SOPT".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Iids(vec![20])],
        );
        // 3 of your Digimon ⇒ -21000 on a 12000 DP body, so the §17 rule check deletes it.
        assert!(!e.committed().players[1].battle.iter().any(|i| i.iid == 20));
    }
}
