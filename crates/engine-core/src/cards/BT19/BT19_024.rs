//! BT19-024 MarineBullmon（マリンブルモン） — Digimon / Blue / Lv.5 / DP 7000 / play cost 7 / Ultimate / Data /
//!   [Mollusk]/[LIBERATOR].
//! Digivolve: Blue Lv.4: Cost 3.
//! [Effect]
//!   ＜Decode (Blue Lv.4)＞ (When this Digimon would leave the battle area other than in battle, you
//!     may play 1 level 4 blue Digimon card from its digivolution cards without paying the cost.)
//!   [On Play] [When Digivolving] You may place 1 Digimon card with [Aqua] or [Sea Animal] in any of
//!     its traits from your hand as 1 of your Digimon's bottom digivolution card.
//!   (Rule) Trait: Has [Aquatic] Type.
//! [Inherited]
//!   [End of Attack] [Once Per Turn] You may play 1 level 4 or lower Digimon card with [Aqua] or
//!     [Sea Animal] in any of its traits from this Digimon's digivolution cards without paying the cost.
//! [Security] (none)
//! Q&A: Q3078 — the (Rule) always treats this card as if it also has the [Aquatic] type trait.
//!
//! - inherited `[End of Attack][OPT]` (BT12-032 play-under idiom, host = self): optional free-play of a
//!   ≤Lv.4 [Aqua]/[Sea Animal] Digimon from THIS Digimon's (the carrier's) own digivolution cards.
//!
//! References: §8-1-2-7.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt19_024::DECODE_GATE;
use crate::decision::prompt::catalog::bt19_024::DECODE_PICK;
use crate::decision::prompt::catalog::bt19_024::EOA_GATE;
use crate::decision::prompt::catalog::bt19_024::EOA_PICK;
use crate::decision::prompt::catalog::bt19_024::PLACE_CARD_PICK;
use crate::decision::prompt::catalog::bt19_024::PLACE_GATE;
use crate::decision::prompt::catalog::bt19_024::PLACE_HOST_PICK;

/// "level 4 blue Digimon card" — the ＜Decode＞ play candidate (printed read on an under-card).
fn is_blue_lv4_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_colors().contains(&Color::Blue)
        && d.printed_level().equal_to(4)
}

/// "Digimon card with [Aqua] or [Sea Animal] in any of its traits".
fn is_aqua_or_sea_animal(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && has_aqua_trait(&d, &crate::card_query::catalog::bt19_024::TRAIT_CONTAINS_1)
}

/// "level 4 or lower Digimon card with [Aqua] or [Sea Animal] in any of its traits".
fn is_aqua_or_sea_animal_le4(d: LiveCard<'_>) -> bool {
    is_aqua_or_sea_animal(d) && d.is_level_at_most(4)
}

/// `(stack_index, card)` for every under-card (strictly below the top) of field instance `host`
/// that passes `accept`.
fn under_cards(ctx: &Ctx, host: Iid, accept: fn(LiveCard<'_>) -> bool) -> Vec<(usize, CardId)> {
    let mut out = Vec::new();
    if let Some(inst) = ctx.game.instance(&host) {
        for (i, source_id, d) in inst.under_cards_with_ids(ctx.registry) {
            if accept(d) {
                out.push((i, source_id.to_string()));
            }
        }
    }
    out
}

/// ＜Decode (Blue Lv.4)＞: when this would leave OTHER THAN in battle, optionally free-play a level-4
/// blue Digimon card from this Digimon's own digivolution cards.
fn decode_on_leave(ctx: &ActivationCtx) -> RunResult {
    let Event::WouldLeave { battle, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if battle {
        return Ok(Outcome::Nothing); // "other than in battle"
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let cands = under_cards(ctx, me.clone(), is_blue_lv4_digimon);
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DECODE_GATE, |ctx| {
        let locations: Vec<_> = cands
            .iter()
            .map(|(position, _)| (me.clone(), *position))
            .collect();
        let Some(selected) = ctx
            .for_play(
                ctx.controller,
                CardZone::Under,
                ctx.choose_under_locations_prompt(&locations, (1, 1), &DECODE_PICK),
            )?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::PlayUnderCardAsDigimon {
            card: selected,
            payment: Payment::WithoutPaying,
            trigger_on_play: true,
            then_grant: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// [On Play]/[When Digivolving]: optionally place 1 [Aqua]/[Sea Animal] from hand as the BOTTOM
/// digivolution card of 1 of your Digimon.
fn place_aqua_from_hand(ctx: &ActivationCtx) -> RunResult {
    let hand_cands: Vec<(usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(is_aqua_or_sea_animal))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    let hosts = ctx.all_digimons(Filter::your_digimon());
    if hand_cands.is_empty() || hosts.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLACE_GATE, |ctx| {
        let opts: Vec<CardId> = hand_cands.iter().map(|(_, c)| c.clone()).collect();
        let Some((selected, host)) = ctx.choose_cards_and_host(
            opts,
            vec![CardZone::Hand; hand_cands.len()],
            (1, 1),
            &hosts,
            false,
            &PLACE_CARD_PICK,
            &PLACE_HOST_PICK,
        )?
        else {
            return Ok(Outcome::Nothing);
        };
        let Some((hand_index, _)) = selected
            .first()
            .and_then(|&position| hand_cands.get(position))
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![
            Op::PlaceHandCardUnderAsDigivolution {
                host,
                hand_index,
                bottom: true,
            },
        ]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// Inherited [End of Attack][OPT]: optionally free-play a ≤Lv.4 [Aqua]/[Sea Animal] Digimon from THIS
/// Digimon's (the carrier's) own digivolution cards.
fn inherited_eoa_play_aqua(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let cands = under_cards(ctx, me.clone(), is_aqua_or_sea_animal_le4);
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&EOA_GATE, |ctx| {
        let locations: Vec<_> = cands
            .iter()
            .map(|(position, _)| (me.clone(), *position))
            .collect();
        let Some(selected) = ctx
            .for_play(
                ctx.controller,
                CardZone::Under,
                ctx.choose_under_locations_prompt(&locations, (1, 1), &EOA_PICK),
            )?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::PlayUnderCardAsDigimon {
            card: selected,
            payment: Payment::WithoutPaying,
            trigger_on_play: true,
            then_grant: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT19-024",
    name: "マリンブルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::MOLLUSK, crate::TypeTrait::LIBERATOR],
    rule_traits: &["水棲型"],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] You may place 1 Digimon card with [Aqua] or [Sea Animal] in any of its traits from your hand as 1 of your Digimon's bottom digivolution card.",
                "【登場時】【進化時】自分の手札から、特徴に「水棲」を含むデジモンカード1枚を自分のデジモン1体の進化元の下に置ける。",
                "【登場時】【進化時】從我方手牌中，可將1張含有「水棲」特徵的數碼寶貝卡放置在我方1隻數碼寶貝的進化元下面。",
                "【登场时】【进化时】可以从我方的手牌中，将1张特征中包含“水栖”的数码宝贝卡牌置于我方1只数码宝贝的进化源最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[3],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[End of Attack] [Once Per Turn]",
                "【アタック終了時】[ターンに1回]",
                "【攻擊結束時】［每回合1次］",
                "【攻击结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of Attack] [Once Per Turn] You may play 1 level 4 or lower Digimon card with [Aqua] or [Sea Animal] in any of its traits from this Digimon's digivolution cards without paying the cost.",
                "【アタック終了時】[ターンに1回]このデジモンの進化元から、特徴に「水棲」を含むLv.4以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【攻擊結束時】［每回合1次］從此數碼寶貝的進化元中，1張含有「水棲」特徵Lv.4以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【攻击结束时】[每回合1次]可以从此数码宝贝的进化源中，不支付费用登场1张特征中包含“水栖”且等级不高于Lv.4的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-registration-0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "＜Decode (Blue Lv.4)＞ (When this Digimon would leave the battle area other than in battle, you may play 1 level 4 blue Digimon card from its digivolution cards without paying the cost.)",
                "≪デコード《青Lv.4》≫（このデジモンがバトル以外でバトルエリアを離れるとき、このデジモンの進化元から、青のLv.4のデジモンカード1枚をコストを支払わずに登場できる）",
                "《解碼《藍Lv.4》》（此數碼寶貝因對戰以外的原因離開戰鬥區時，從此數碼寶貝的進化元中，1張藍色Lv.4的數碼寶貝卡不需耗費消耗值即可登場）",
                "≪解码《蓝色Lv.4》≫\n（当此数码宝贝因战斗以外的方式将要离开战斗区时，可以从此数码宝贝进化源中，不支付费用登场1张Lv.4的蓝色数码宝贝卡牌）",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WouldLeaveSelf,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| decode_on_leave(ctx),
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| place_aqua_from_hand(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| place_aqua_from_hand(ctx),
            },
        ),
        Effect::new(
            When::EndOfAttack,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_eoa_play_aqua(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A blue Lv.4 Digimon — a valid ＜Decode＞ play candidate (under-card).
    static BLUE4: CardDef = CardDef {
        number: "T-BLUE4",
        name: "Blue4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A 水棲型 Lv.4 Digimon — hand-place candidate AND inherited-EoA play candidate.
    static AQUA4: CardDef = CardDef {
        number: "T-AQUA4",
        name: "Aqua4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::AQUATIC],
        ..CardDef::EMPTY
    };
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static SRC4: CardDef = CardDef {
        number: "T-SRC4",
        name: "Bluemon4",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A p1 [Main] effect that deletes iid 1 — an EFFECT (non-battle) leave.
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deletermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn has_aquatic_rule_trait() {
        let traits: Vec<&str> = test_base_traits(&CARD).collect();
        assert!(traits.contains(&"軟体型"), "keeps the printed 軟体型 type");
        assert!(traits.contains(&"水棲型"), "gains the (Rule) 水棲型 type");
    }

    // ＜Decode＞: an EFFECT deletion (battle = false) of MarineBullmon → opt in → free-play a blue Lv.4
    // from its own under-cards; MarineBullmon still leaves.
    #[test]
    fn decode_plays_blue_lv4_on_effect_leave() {
        let reg = Registry::new(vec![&CARD, &BLUE4, &DELETER, &FILLER]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn — p1's effect deletes p0's MarineBullmon
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = -3;
        g.next_iid = 50;
        // p0 MarineBullmon (iid 1) with a blue Lv.4 under-card.
        g.players[0].battle.push(inst(1, &["T-BLUE4", "BT19-024"]));
        g.players[1].battle.push(inst(20, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 20 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseGrouped {
                    groups, locations, ..
                } => {
                    let source = *groups[0].eligible.first().expect("source");
                    let host = groups[1]
                        .eligible
                        .iter()
                        .copied()
                        .find(|&index| {
                            locations
                                .get(index)
                                .and_then(Option::as_ref)
                                .is_some_and(|location| location.iid == 2)
                        })
                        .expect("intended host");
                    e.answer_choice(Answer::Indices(vec![source, host]))
                }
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
            "MarineBullmon left (no prevent)"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-BLUE4".to_string()]),
            "the blue Lv.4 under-card was free-played"
        );
    }

    // "Other than in battle": a battle loss never offers ＜Decode＞.
    #[test]
    fn decode_not_offered_on_battle_leave() {
        let reg = Registry::new(vec![&CARD, &BLUE4, &TOP, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 50;
        // MarineBullmon (DP 7000) attacks a suspended bigger Digimon (DP 11000) → loses in battle.
        g.players[0].battle.push(inst(1, &["T-BLUE4", "BT19-024"]));
        let mut foe = inst(20, &["T-TOP"]);
        foe.suspended = true;
        g.players[1].battle.push(foe);
        let mut e = Engine::new(g, &reg);
        // A clean battle deletion offers NO decision (＜Decode＞ is gated off "other than in battle"):
        // the whole action settles without a single gate.
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(20),
            }),
            StepResult::Idle,
            "no ＜Decode＞ gate on a battle leave"
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "MarineBullmon lost the battle"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-BLUE4".to_string()]),
            "no ＜Decode＞ play on a battle leave"
        );
    }

    // [On Play]: place an [Aqua] hand card as the bottom digivolution card of an ally Digimon.
    #[test]
    fn on_play_places_aqua_under_ally() {
        let reg = Registry::new(vec![&CARD, &AQUA4, &SRC4, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT19-024".into(), "T-AQUA4".into()];
        g.players[0].battle.push(inst(2, &["T-SRC4"])); // a host ally already in play
        g.players[0].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseGrouped {
                    groups, locations, ..
                } => {
                    let source = *groups[0].eligible.first().expect("source");
                    let host = groups[1]
                        .eligible
                        .iter()
                        .copied()
                        .find(|&index| {
                            locations
                                .get(index)
                                .and_then(Option::as_ref)
                                .is_some_and(|location| location.iid == 2)
                        })
                        .expect("intended host");
                    e.answer_choice(Answer::Indices(vec![source, host]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // the [Aqua] hand card
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])), // place under the ally
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("ally host");
        assert_eq!(
            host.stack_bottom().map(String::as_str),
            Some("T-AQUA4"),
            "[Aqua] placed at the bottom"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-AQUA4"),
            "the placed card left the hand"
        );
    }

    // effect[2] [When Digivolving]: same place-under body, driven by a real digivolve action.
    #[test]
    fn when_digivolving_places_aqua_under_ally() {
        let reg = Registry::new(vec![&CARD, &AQUA4, &SRC4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-SRC4"])); // Lv.4 blue digivolve source
        g.players[0].hand = vec!["BT19-024".into(), "T-AQUA4".into()];
        g.players[0].deck = vec!["T-SRC4".into()]; // §8-1-3 draw
        g.players[0].battle.push(inst(2, &["T-SRC4"])); // a host ally already in play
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
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseGrouped {
                    groups, locations, ..
                } => {
                    let source = *groups[0].eligible.first().expect("source");
                    let host = groups[1]
                        .eligible
                        .iter()
                        .copied()
                        .find(|&index| {
                            locations
                                .get(index)
                                .and_then(Option::as_ref)
                                .is_some_and(|location| location.iid == 2)
                        })
                        .expect("intended host");
                    e.answer_choice(Answer::Indices(vec![source, host]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // the [Aqua] hand card
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&2) => {
                    e.answer_choice(Answer::Iids(vec![2])) // place under the ally
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("ally host");
        assert_eq!(
            host.stack_bottom().map(String::as_str),
            Some("T-AQUA4"),
            "[Aqua] placed at the bottom via [When Digivolving]"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-AQUA4"),
            "the placed card left the hand"
        );
    }

    // Inherited [End of Attack][OPT]: while MarineBullmon is a digivolution card and the carrier
    // attacks, optionally free-play a ≤Lv.4 [Aqua] from the carrier's own digivolution cards.
    #[test]
    fn inherited_end_of_attack_plays_aqua_from_under() {
        let reg = Registry::new(vec![&CARD, &AQUA4, &TOP, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 50;
        // Carrier iid 1: bottom = [Aqua] Lv.4, then MarineBullmon (the inherited box), top = T-TOP.
        g.players[0]
            .battle
            .push(inst(1, &["T-AQUA4", "BT19-024", "T-TOP"]));
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseGrouped {
                    groups, locations, ..
                } => {
                    let source = *groups[0].eligible.first().expect("source");
                    let host = groups[1]
                        .eligible
                        .iter()
                        .copied()
                        .find(|&index| {
                            locations
                                .get(index)
                                .and_then(Option::as_ref)
                                .is_some_and(|location| location.iid == 2)
                        })
                        .expect("intended host");
                    e.answer_choice(Answer::Indices(vec![source, host]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-AQUA4".to_string()]),
            "the ≤Lv.4 [Aqua] under-card was free-played at end of attack"
        );
    }
}
