//! EX6-028 Seraphimon ACE（セラフィモンACE） — Digimon / Yellow·Blue / Lv.6 / DP 12000 / play 7 / Mega / Vaccine /
//!   [Seraph]·[Three Great Angels].
//! Digivolve (standard): Yellow/Blue Lv.5: Cost 4 (§4-24 "/" = OR → two single-colour OR lines).
//! [Special Digivolution Condition] [Digivolve] [MagnaAngemon]: Cost 3.
//! [Effect]
//!   {Hand} [Counter] ＜Blast Digivolve＞ (One of your Digimon may digivolve into this card without
//!     paying the cost.)
//!   [On Play] [When Digivolving] ＜Recovery +1 ≪Deck≫＞
//!   [All Turns] [Once Per Turn] When a card is added to your security stack, return 1 of your
//!     opponent's Digimon with as high or lower a level as the number of your security cards to the
//!     hand.
//!   [Special Rule] ＜Overflow (-4)＞
//! [Inherited] (none)
//! [Security] (none)
//! Q&A:
//!   Q3747 — if MagnaAngemon's [When Digivolving] digivolves into this card and THEN a card is placed
//!     at the bottom of security, this card's own [On Play]/[When Digivolving] ＜Recovery＞ resolves
//!     first (it is the effect being activated); the [All Turns] add-trigger is queued and resolves
//!     after (standard §15-4-3 pending order — the two are naturally distinct effect boxes, no special
//!     handling needed here).
//!
//! - properties: ＜Blast Digivolve＞ ＜Overflow (-4)＞ (§4-19 ACE).
//!
//! References: §2-3-1-4.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex6_028::RETURN_PROMPT;

fn hand_counter_blast(ctx: &Ctx) -> RunResult {
    let sources = ctx.blast_digivolve_sources("EX6-028");
    if sources.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(target) = ctx
        .pick_from_iids_prompt(sources, 0, 1, &BLAST_DIGIVOLVE_PROMPT)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::BlastDigivolve {
        target,
        hand_index: match ctx.activating_hand_idx() {
            Some(index) => index,
            None => return Ok(Outcome::Nothing),
        },
        payment: Payment::WithoutPaying,
    }]))
}

/// `[On Play]`/`[When Digivolving]`: ＜Recovery +1 (Deck)＞.
fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::ToSecurityFromDeck {
        player: ctx.controller,
        n: 1,
    }]))
}

/// `[All Turns][Once Per Turn]` `When::CardAddedToSecurity` — reacts only to OUR OWN security.
fn on_security_added(ctx: &Ctx) -> RunResult {
    let Some(_added) = ctx.event.security_added_to(ctx.controller) else {
        return Ok(Outcome::Nothing);
    };
    // "with as high or lower a level as the number of your security cards" — read the count LIVE
    // (post-add). A level-less opponent Digimon is never eligible (`max_level` needs a printed level).
    let sec_count = ctx.game.security_len(ctx.controller);
    let cap = u8::try_from(sec_count).unwrap_or(u8::MAX);
    // "return 1 of your opponent's Digimon … to the hand" (mandatory if an eligible target exists).
    if let Some(target) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().max_level(cap),
        false,
        &RETURN_PROMPT,
    )? {
        return Ok(Outcome::Sequence(vec![Op::ReturnToHand { iid: target }]));
    }
    Ok(Outcome::Nothing)
}

pub static CARD: CardDef = CardDef {
    number: "EX6-028",
    name: "セラフィモンACE",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Blue],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        // Standard "Yellow/Blue Lv.5: Cost 4" — §4-24 OR → two single-colour lines.
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [MagnaAngemon]: Cost 3 (bare bracket = exact).
        DigivolveReq {
            name_exact: Some("ホーリーエンジェモン"),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::SERAPH,
        crate::TypeTrait::THREE_GREAT_ANGELS,
    ],
    also_named: &["セラフィモン"],
    properties: &[Property::BlastDigivolve, Property::Overflow(4)],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "{Hand} [Counter]",
                "［手札］【カウンター】",
                "［手牌］【反擊】",
                "[手牌]【反击】",
            )),
            text: PromptText::new(
                "{Hand} [Counter] ＜Blast Digivolve＞ (One of your Digimon may digivolve into this card without paying the cost.)",
                "［手札］【カウンター】≪ブラスト進化≫（自分のデジモンをこのカードにコストを支払わずに進化できる）",
                "［手牌］【反擊】《BLAST進化》（我方數碼寶貝不需耗費消耗值即可進化成這張卡片）",
                "[手牌]【反击】《突风进化》（我方的数码宝贝可以不支付费用进化成此卡牌）",
            ),
        },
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
                "[On Play] [When Digivolving] ＜Recovery +1 ≪Deck≫＞",
                "【登場時】【進化時】≪リカバリー+1《デッキ》≫",
                "【登場時】【進化時】《復活+1《卡組》》",
                "【登场时】【进化时】《恢复+1〈卡组〉》",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-4",
            registrations: &[3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When a card is added to your security stack, return 1 of your opponent's Digimon with as high or lower a level as the number of your security cards to the hand.",
                "【お互いのターン】[ターンに1回]自分のセキュリティが増えたとき、自分のセキュリティの枚数以下のLv.の相手のデジモン1体を手札に戻す。",
                "【雙方回合】［每回合1次］我方安全區卡片增加時，將對方1隻Lv.低於等於我方安全區卡片張數的數碼寶貝放回手牌。",
                "【双方的回合】[每回合1次]当我方的安防卡牌增加时，将对方1只Lv.数值不高于我方安防卡牌张数的数码宝贝放回到其手牌中。",
            ),
        },
    ],
    effects: &[
        Effect::hand(
            HandTiming::Counter,
            EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| hand_counter_blast(ctx),
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::CardAddedToSecurity,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_security_added(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static MAGNA: CardDef = CardDef {
        number: "T-MAGNA",
        name: "ホーリーエンジェモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static OPP3: CardDef = CardDef {
        number: "T-OPP3",
        name: "Oppmon3",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP6: CardDef = CardDef {
        number: "T-OPP6",
        name: "Oppmon6",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static JUNK: CardDef = CardDef {
        number: "T-JUNK",
        name: "ジャンクモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 10;
        g.memory = 8;
        g.next_iid = 40;
        g
    }

    // A trait-less Lv.5 body of the first printed digivolve colour — the blast source (and it
    // matches only ONE printed line, so the blast asks no line question of its own).
    static T_SRC5: CardDef = CardDef {
        number: "T-SRC5B",
        name: "Src5bmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    static T_ATK: CardDef = CardDef {
        number: "T-ATKB",
        name: "Attackbmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static T_JUNK: CardDef = CardDef {
        number: "T-JUNKB",
        name: "Junkbmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    // effect[0] {Hand}[Counter] ＜Blast Digivolve＞: during the opponent's attack this ACE digivolves
    // out of hand onto the Lv.5 source for free.
    #[test]
    fn hand_counter_blast_digivolves_a_source_for_free() {
        let reg = Registry::new(vec![&CARD, &T_SRC5, &T_ATK, &T_JUNK]);
        let mut g = base();
        g.turn = 1; // the opponent's turn — the counter window belongs to p0
        g.memory = -3; // memory on the turn player's side (§6-1-4)
        g.players[0].battle.push(inst(1, &["T-SRC5B"]));
        g.players[0].hand = vec!["EX6-028".into()];
        g.players[0].security = vec!["T-JUNKB".into()];
        g.players[0].deck = vec!["T-JUNKB".into(); 4];
        g.players[1].battle.push(inst(20, &["T-ATKB"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 20,
                target: crate::AttackTargetData::Player,
            },
            &[
                // §11-3-1: the counter window IS the declaration.
                Answer::Indices(vec![0]),
                Answer::Iids(vec![1]),
            ],
        );
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("EX6-028"),
            "blast-digivolved onto the source"
        );
        assert_eq!(c.memory, -3, "＜Blast Digivolve＞ pays no cost");
    }

    // [On Play] (effect index 1): a from-hand play ＜Recovery +1 ≪Deck≫＞s.
    #[test]
    fn on_play_recovers_one_security_from_the_deck() {
        let reg = Registry::new(vec![&CARD, &T_JUNK]);
        let mut g = base();
        g.players[0].hand = vec!["EX6-028".into()];
        g.players[0].security = vec!["T-JUNKB".into()];
        g.players[0].deck = vec!["T-JUNKB".into(); 4];
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::PlayFromHand { player: 0, idx: 0 }, &[]);
        let c = e.committed();
        assert_eq!(c.players[0].security.len(), 2, "＜Recovery +1＞");
        assert_eq!(c.players[0].deck.len(), 3, "…off the deck top");
        assert_eq!(c.memory, 8 - 7, "the printed play cost was paid");
    }

    #[test]
    fn ace_alias_blast_overflow_and_special_digivolve() {
        assert!(
            CARD.properties.contains(&Property::Overflow(4)),
            "＜Overflow (-4)＞"
        );
        assert!(CARD.properties.contains(&Property::BlastDigivolve));
        assert!(crate::test_name_is(&CARD, "セラフィモン"), "ACE alias");
        assert!(crate::test_name_is(&CARD, "セラフィモンACE"));
        assert_eq!(
            CARD.digivolve.len(),
            3,
            "Yellow OR Blue Lv.5 + [MagnaAngemon] special line"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("ホーリーエンジェモン") && r.cost == 3),
            "[Digivolve] [MagnaAngemon]: Cost 3 (exact name)"
        );
    }

    // Digivolve from MagnaAngemon → ＜Recovery +1＞ ([On Play]) AND the resulting security ADD triggers
    // the [All Turns] box → return an opponent Digimon whose level ≤ the (now 2) security count.
    #[test]
    fn on_play_recovers_then_add_returns_low_level_opponent() {
        let reg = Registry::new(vec![&CARD, &MAGNA, &OPP3, &OPP6, &JUNK]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-MAGNA"])); // MagnaAngemon → digivolve into Seraphimon:3
        g.players[0].hand = vec!["EX6-028".into()];
        g.players[0].deck = vec!["T-JUNK".into(), "T-JUNK".into()]; // §8-1-3 draw + ＜Recovery＞ fuel
        g.players[0].security = vec![SecCard::down("T-JUNK".into())]; // 1 → after ＜Recovery＞ = 2
        g.players[1].battle.push(inst(10, &["T-OPP3"])); // level 3 ≤ 2? NO
        g.players[1].battle.push(inst(11, &["T-OPP6"])); // level 6 ≤ 2? NO
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                // The digivolve COST line pick (cost 3 [MagnaAngemon] vs cost 4 colour) — either is
                // fine. Answered with Number, NOT Iids (an Iids answer to a ChooseMode busy-loops).
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        // ＜Recovery +1＞ raised security 1 → 2.
        assert_eq!(
            c.players[0].security.len(),
            2,
            "＜Recovery +1 (Deck)＞ added a security card"
        );
        // Both opponent Digimon are level 3/6 > 2 → NOT eligible → neither returned.
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "level-3 > 2 → not returned"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "level-6 > 2 → not returned"
        );
    }

    // With enough security, the add returns a low-level opponent Digimon; a level-less one is NEVER
    // eligible even at a high count.
    #[test]
    fn add_returns_eligible_and_never_level_less() {
        static LEVELLESS: CardDef = CardDef {
            number: "T-LVL0",
            name: "Levelless",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        let mut g = base();
        g.players[0].battle.push(inst(1, &["EX6-028"])); // reactor already in play
        // 3 security already; a ＜Recovery＞-style add via a helper op will bump the count read live.
        g.players[0].security = vec![
            SecCard::down("T-JUNK".into()),
            SecCard::down("T-JUNK".into()),
            SecCard::down("T-JUNK".into()),
        ];
        g.players[0].deck = vec!["T-JUNK".into()];
        g.players[1].battle.push(inst(10, &["T-OPP3"])); // level 3 ≤ (security count after add)
        g.players[1].battle.push(inst(11, &["T-LVL0"])); // level-less → never eligible
        // Drive a security ADD to p0 via a second p0 Digimon whose [Main] does ＜Recovery +1＞.
        static RECOVER: CardDef = CardDef {
            number: "T-REC",
            name: "Recovermon",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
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
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::ToSecurityFromDeck {
                                player: ctx.controller,
                                n: 1,
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &OPP3, &LEVELLESS, &JUNK, &RECOVER]);
        g.players[0].battle.push(inst(2, &["T-REC"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                // The return pick: only the level-3 opponent (iid 10) is eligible.
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    // Assert the level-less iid 11 is NOT offered.
                    assert!(
                        !options.contains(&11),
                        "a level-less opponent Digimon is never eligible"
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
            "the level-3 opponent was returned to hand"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the level-less opponent stays"
        );
    }
}
