//! EX10-074 Beelzemon ACE（ベルゼブモンACE） — Digimon / Purple·Black / Lv.6 / DP 12000 / play cost 7 / Mega / Virus /
//!   [Demon Lord]·[Seven Great Demon Lords].
//! Digivolve (standard): Purple·Black Lv.5: Cost 4 (§4-24 two single-colour OR lines).
//!   [Special Digivolution Condition] [Digivolve] While you have 20 or more cards in trash,
//!     Lv.3 w/[Impmon] in name: Cost 4.
//! [Effect]
//!   {Hand} [Counter] ＜Blast Digivolve＞ (Your Digimon may digivolve into this card without paying
//!     the cost.)
//!   [On Play] [When Digivolving] [When Attacking] Trash the top 2 cards of your deck. Then, delete 1
//!     of your opponent's play cost 6 or lower Digimon. For every 10 cards in your trash, add 3 to the
//!     play cost maximum.
//!   [On Play] [When Digivolving] If you have 10 or more cards in your trash, by returning 2
//!     non-Digi-Egg cards from your trash to the top of the deck, ＜De-Digivolve 2＞ 1 of your
//!     opponent's Digimon.
//! [Special Rule] ＜Overflow (-4)＞ (As this card moves from the field or under a card to an area
//!   other than those, lose 4 memory.)
//! [Inherited] (none — a Lv.6 Mega ACE prints no inherited box) / [Security] (none)
//!
//! References: Q5189, Q5190, Q5191, §15-7, §2-3-1-4, §4-19.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex10_074::DEDIGIVOLVE_PICK;
use crate::decision::prompt::catalog::ex10_074::DELETE_PICK;
use crate::decision::prompt::catalog::ex10_074::RETURN_GATE;
use crate::decision::prompt::catalog::ex10_074::RETURN_PICK;

/// SDC condition: "while you have 20 or more cards in trash".
fn twenty_or_more_in_trash(c: &PersistentCtx) -> bool {
    c.game.trash_len(c.controller) >= 20
}

/// SDC source predicate: a Lv.3 card (the "Lv.3 w/[Impmon] in name" line — the name half rides
/// `from_name_contains`, this adds the level == 3 constraint).
fn is_level_3(d: &LiveCard<'_>) -> bool {
    d.is_level(3)
}

/// `{Hand}[Counter] ＜Blast Digivolve＞`: a source Digimon may digivolve into this card for free.
fn hand_counter_blast(ctx: &Ctx) -> RunResult {
    let sources = ctx.blast_digivolve_sources("EX10-074");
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

/// `[On Play]`/`[When Digivolving]`/`[When Attacking]`: trash the top 2 of your deck, then delete 1
/// opponent Digimon within the DYNAMIC cost cap `6 + (trash.len()/10)*3`. The cap is read AFTER the
/// mill (the milled cards join the trash first).
fn mill2_delete(ctx: &Ctx) -> RunResult {
    // "Then, delete …" runs on the board the mill left (Q1494), so the cap counts the cards that
    // really landed in the trash rather than the number the deck was expected to give.
    Ok(Outcome::then_sequence(
        vec![Op::TrashTopDeck {
            player: ctx.controller,
            n: 2,
        }],
        |ctx, _applied| {
            // "For every 10 cards in your trash, add 3 to the play cost maximum."
            let cap = 6i32 + (ctx.game.trash_len(ctx.controller) / 10) as i32 * 3;
            // "delete 1 of your opponent's play cost 6-or-lower (+cap) Digimon" (Digimon only).
            let Some(target) = ctx.pick_digimon_prompt(
                Filter::opponent_digimon().max_play_cost(cap),
                false,
                &DELETE_PICK,
            )?
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::Delete { iid: target }]))
        },
    ))
}

/// A non-Digi-Egg card (the return-cost candidate; `CardFilter` can't express negation).
fn is_non_digi_egg(d: LiveCard<'_>) -> bool {
    d.printed_card_type() != CardType::DigiEgg
}

/// `[On Play]`/`[When Digivolving]`: if ≥10 in trash, by returning 2 non-Digi-Egg cards from trash to
/// the deck TOP (all-or-nothing cost, Q5190), ＜De-Digivolve 2＞ 1 opponent Digimon.
const DEDIGIVOLVE_BY_RETURNING_TWO_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let p = ctx.controller;
        // "If you have 10 or more cards in your trash."
        if ctx.game.trash_len(p) < 10 {
            return false;
        }
        // The eligible (non-Digi-Egg) trash indices — the cost pool.
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&RETURN_GATE),
        payment: CostPlan::One(CostPart::ReturnTrashToDeck {
            auto_all: false,
            opponent: false,
            accept: is_non_digi_egg,
            count: CostCardCount::Exact(2),
            prompt: &RETURN_PICK,
            position: CostPlacementPosition::Top,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let mut ops: Vec<Op> = Vec::new();
            // ＜De-Digivolve 2＞ 1 opponent Digimon (mandatory once the cost is paid).
            if let Some(iid) =
                ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIGIVOLVE_PICK)?
            {
                ops.push(Op::DeDigivolve { iid, max: 2 });
            }
            Ok(ops_or_nothing(ops))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX10-074",
    name: "ベルゼブモンACE",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Black],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        // §4-24: the printed Purple·Black Lv.5 line = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::DEMON_LORD,
        crate::TypeTrait::SEVEN_GREAT_DEMON_LORDS,
    ],
    also_named: &["ベルゼブモン"],
    conditional_digivolve_from: &[ConditionalDigivolveFrom {
        kind: DigivolveLineKind::Condition,
        from_name: None,
        from_name_contains: Some("インプモン"), // "Lv.3 w/[Impmon] in name" (name-contains)
        from_pred: Some(is_level_3),            // AND level == 3
        cost: 4,
        condition: twenty_or_more_in_trash, // "while you have 20 or more cards in trash" (Q5191)
    }],
    properties: &[Property::BlastDigivolve, Property::Overflow(4)],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "{Hand} [Counter]",
                "{手札}【カウンター】",
                "｛手牌｝【反擊】",
                "{手牌}【反击】",
            )),
            text: PromptText::new(
                "{Hand} [Counter] ＜Blast Digivolve＞",
                "{手札}【カウンター】≪ブラスト進化≫（自分のデジモンをこのカードにコストを支払わずに進化できる）",
                "｛手牌｝【反擊】《BLAST進化》（我方數碼寶貝不需耗費消耗值即可進化成這張卡片）",
                "{手牌}【反击】《突风进化》（我方的数码宝贝可以不支付费用进化成此卡牌）",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[3, 1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving] [When Attacking]",
                "【登場時】【進化時】【アタック時】",
                "【登場時】【進化時】【攻擊時】",
                "【登场时】【进化时】【攻击时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] [When Attacking] Trash the top 2 cards of your deck. Then, delete 1 of your opponent's play cost 6 or lower Digimon. For every 10 cards in your trash, add 3 to the play cost maximum.",
                "【登場時】【進化時】【アタック時】自分のデッキの上から2枚破棄する。その後、登場コスト6以下の相手のデジモン1体を消滅させる。自分のトラッシュ10枚ごとに、この効果の登場コスト上限+3。",
                "【登場時】【進化時】【攻擊時】從我方卡組最上面廢除2張卡片。之後，消滅對方1隻登場消耗值6以下的數碼寶貝。我方廢卡區每有10張卡片，此效果的登場消耗值上限+3。",
                "【登场时】【进化时】【攻击时】丢弃我方卡组最上方的2张卡牌。此后，消灭对方1只登场费用不高于6的数码宝贝。我方的废弃区中每有10张卡牌，此效果的登场费用上限+3。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-4",
            registrations: &[4, 5],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] If you have 10 or more cards in your trash, by returning 2 non-Digi-Egg cards from your trash to the top of the deck, ＜De-Digivolve 2＞ 1 of your opponent's Digimon.",
                "【登場時】【進化時】自分のトラッシュが10枚以上なら、自分のトラッシュから、デジタマカード以外のカード2枚をデッキの上に戻すことで、相手のデジモン1体を≪退化2≫。",
                "【登場時】【進化時】若我方廢卡區的卡片10張以上，從我方廢卡區中，將2張數碼蛋卡以外的卡片放回卡組上面，並將對方1隻數碼寶貝《退化2》。",
                "【登场时】【进化时】若我方的废弃区中有10张或更多卡牌，则可从我方的废弃区中，将2张数码蛋卡牌以外的卡牌放回到卡组最上方，并将对方的1只数码宝贝《退化2》。",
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
                run: |ctx| mill2_delete(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| mill2_delete(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| mill2_delete(ctx),
            },
        ),
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &DEDIGIVOLVE_BY_RETURNING_TWO_STAGES,
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &DEDIGIVOLVE_BY_RETURNING_TWO_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.5 source to blast/digivolve into Beelzemon ACE (purple).
    static SRC5: CardDef = CardDef {
        number: "T-SRC5",
        name: "Src5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    // A Lv.3 [Impmon]-name Digimon — the SDC source (name-contains "Impmon").
    static IMPMON: CardDef = CardDef {
        number: "T-IMP",
        name: "インプモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // An opponent Digimon with play cost 6 (≤6 → a legal delete target at the base cap).
    static OPP6: CardDef = CardDef {
        number: "T-OPP6",
        name: "Opp6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    // An opponent Digimon with play cost 8 (>6 at base cap; ≤9 once one +3 tier applies).
    static OPP8: CardDef = CardDef {
        number: "T-OPP8",
        name: "Opp8mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    // A Lv.5 opponent Digimon with 2 digivolution cards (a ＜De-Digivolve 2＞ subject).
    static OPP_STACK: CardDef = CardDef {
        number: "T-OPPSTK",
        name: "Oppstackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        digivolve: &[DigivolveReq {
            colors: &[Color::Blue],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static OPP_UNDER4: CardDef = CardDef {
        number: "T-OPPU4",
        name: "Oppunder4",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP_UNDER3: CardDef = CardDef {
        number: "T-OPPU3",
        name: "Oppunder3",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static EGG: CardDef = CardDef {
        number: "T-EGG",
        name: "Eggmon",
        card_type: CardType::DigiEgg,
        colors: &[Color::Purple],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn registry() -> Registry {
        Registry::new(vec![
            &CARD,
            &SRC5,
            &IMPMON,
            &OPP6,
            &OPP8,
            &OPP_STACK,
            &OPP_UNDER4,
            &OPP_UNDER3,
            &FILLER,
            &EGG,
        ])
    }

    // An opponent Digimon whose play cost is above every reachable `mill2_delete` cap in these tests,
    // so the mill/delete box finds no target and only the ＜De-Digivolve＞ box acts.
    static OPP_HUGE: CardDef = CardDef {
        number: "T-OPPH",
        name: "Opphugemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(15),
        ..CardDef::EMPTY
    };

    fn reg_huge() -> Registry {
        Registry::new(vec![
            &CARD,
            &SRC5,
            &IMPMON,
            &OPP6,
            &OPP8,
            &OPP_STACK,
            &OPP_UNDER4,
            &OPP_UNDER3,
            &FILLER,
            &EGG,
            &OPP_HUGE,
        ])
    }

    // box #1 [On Play] `mill2_delete` (real drive): playing Beelzemon ACE mills the top 2 and deletes
    // a cost-6 opponent at the base cap. The trash stays below 10, so the ＜De-Digivolve＞ box is off.
    #[test]
    fn on_play_real_mills_two_and_deletes_le6() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 7; // play cost 7
        g.next_iid = 50;
        g.players[0].hand = vec!["EX10-074".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()]; // the top-2 mill
        g.players[1].battle.push(inst(2, &["T-OPP6"])); // cost 6 — valid at cap 6
        g.players[1].battle.push(inst(3, &["T-OPP8"])); // cost 8 — invalid at cap 6
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Number(2), Answer::Iids(vec![2])],
        );
        let c = e.committed();
        assert!(c.players[0].deck.is_empty(), "the top 2 were milled");
        assert_eq!(c.players[0].trash.len(), 2);
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 2),
            "the cost-6 opponent was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 3),
            "the cost-8 opponent is above the base cap"
        );
    }

    // box #3 [When Attacking] `mill2_delete` (real drive): the same body off a declared attack.
    #[test]
    fn when_attacking_real_mills_two_and_deletes_le6() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 50;
        let mut atk = inst(1, &["EX10-074"]);
        atk.entered_turn = 1; // not summoning-sick
        g.players[0].battle.push(atk);
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()];
        g.players[1].battle.push(inst(2, &["T-OPP6"]));
        g.players[1].security = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Iids(vec![2])],
        );
        let c = e.committed();
        assert!(c.players[0].deck.is_empty(), "the top 2 were milled");
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 2),
            "[When Attacking] deleted the cost-6 opponent"
        );
    }

    // box #4 [On Play] `dedigivolve_by_returning_two` (real drive): with ≥10 in the trash, returning 2
    // non-Digi-Egg cards to the deck top ＜De-Digivolve 2＞s the opponent. The only opponent Digimon is
    // far above the delete cap, so box #1 does nothing here.
    #[test]
    fn on_play_real_dedigivolves_by_returning_two() {
        let reg = reg_huge();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 7;
        g.next_iid = 50;
        g.players[0].hand = vec!["EX10-074".into()];
        // 9 plain cards + 1 Digi-Egg = 10 (the egg must not be an eligible return card).
        let mut trash = vec!["T-FILL".to_string(); 9];
        trash.push("T-EGG".into());
        g.players[0].trash = (trash).into_iter().map(Into::into).collect();
        // Empty deck → the mill is a no-op, so the trash count (and the cap) stay put.
        g.players[1]
            .battle
            .push(inst(5, &["T-OPPU3", "T-OPPU4", "T-OPPH"])); // cost 15, 2 under-cards
        let mut e = Engine::new(g, &reg);
        act_scripted_with_placement_order(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[
                Answer::Number(2),
                Answer::Optional(Some(Box::new(Answer::Indices(vec![0, 1])))), // return 2 non-egg cards
                Answer::Iids(vec![5]), // the ＜De-Digivolve 2＞ target
                // §16-12: declare the full peel — what the engine used to do on its own.
                Answer::Number(2),
            ],
        );
        let c = e.committed();
        assert_eq!(
            c.players[0].deck.len(),
            2,
            "2 trash cards went back on top of the deck"
        );
        assert_eq!(c.players[0].trash.len(), 8);
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-EGG"),
            "the Digi-Egg was never an eligible return card"
        );
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 5)
                .map(|i| i.stack().to_vec()),
            Some(vec!["T-OPPU3".to_string()]),
            "＜De-Digivolve 2＞ trashed the top 2 cards of the stack, leaving the bottom one"
        );
    }

    // box #5 [When Digivolving] `dedigivolve_by_returning_two` (real drive): the same body off a real
    // digivolve (the printed Purple Lv.5 OR-line, cost 4).
    #[test]
    fn when_digivolving_real_dedigivolves_by_returning_two() {
        let reg = reg_huge();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-SRC5"])); // the digivolve source
        g.players[0].hand = vec!["EX10-074".into()];
        g.players[0].deck = vec!["T-FILL".into()]; // exactly the §8-1-3 draw; nothing left to mill
        let mut trash = vec!["T-FILL".to_string(); 9];
        trash.push("T-EGG".into());
        g.players[0].trash = (trash).into_iter().map(Into::into).collect();
        g.players[1]
            .battle
            .push(inst(5, &["T-OPPU3", "T-OPPU4", "T-OPPH"]));
        let mut e = Engine::new(g, &reg);
        act_scripted_with_placement_order(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[
                Answer::Number(2),
                Answer::Optional(Some(Box::new(Answer::Indices(vec![0, 1])))),
                Answer::Iids(vec![5]),
                // §16-12: declare the full peel — what the engine used to do on its own.
                Answer::Number(2),
            ],
        );
        let c = e.committed();
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 5)
                .map(|i| i.stack().to_vec()),
            Some(vec!["T-OPPU3".to_string()]),
            "[When Digivolving] ＜De-Digivolve 2＞ trashed the top 2, leaving the bottom card"
        );
        assert_eq!(c.players[0].trash.len(), 8, "2 cards left the trash");
    }

    // box #0 {Hand}[Counter] ＜Blast Digivolve＞ (real drive): while the opponent attacks, this card
    // comes out of the hand onto one of your Digimon for free.
    #[test]
    fn hand_counter_blast_digivolves_a_source_for_free() {
        let reg = reg_huge();
        let mut g = Game::new();
        g.turn = 1; // the OPPONENT's turn — the counter window belongs to p0
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-SRC5"])); // the blast source
        g.players[0].hand = vec!["EX10-074".into()];
        g.players[0].security = vec!["T-FILL".into(); 2];
        // The attacker is far above the delete cap and has no digivolution cards, so neither
        // [When Digivolving] box can act — the blast itself is the only board change to assert.
        g.players[1].battle.push(inst(10, &["T-OPPH"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 10,
                target: crate::AttackTargetData::Player,
            },
            &[
                // §11-3-1: the counter window IS the declaration.
                Answer::Indices(vec![0]),
                Answer::Iids(vec![1]),
                Answer::Number(2),
            ], // take the blast in the counter window
        );
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("EX10-074"),
            "blast-digivolved onto the source"
        );
        assert_eq!(c.memory, -3, "＜Blast Digivolve＞ pays no cost");
    }

    #[test]
    fn data_lines() {
        assert_eq!(CARD.level, 6);
        assert_eq!(CARD.colors, &[Color::Purple, Color::Black]);
        assert_eq!(CARD.also_named, &["ベルゼブモン"]);
        assert!(CARD.properties.contains(&Property::BlastDigivolve));
        assert!(CARD.properties.contains(&Property::Overflow(4)));
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() == 1),
            "dual-colour = OR lines"
        );
        assert_eq!(CARD.conditional_digivolve_from.len(), 1);
        assert_eq!(
            CARD.conditional_digivolve_from[0].from_name_contains,
            Some("インプモン"),
            "SDC name-contains"
        );
    }

    // SDC (Q5191): with ≥20 cards in trash a Lv.3 [Impmon]-name Digimon may digivolve into Beelzemon
    // ACE for cost 4, ignoring the printed Purple·Black Lv.5 requirement. REVERT-PROOF: below 20 the
    // line is unavailable, so the Lv.3 Impmon can't digivolve at all.
    #[test]
    fn sdc_impmon_digivolves_with_twenty_in_trash() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-IMP"])); // the Lv.3 Impmon source
        g.players[0].hand = vec!["EX10-074".into()];
        g.players[0].trash = vec!["T-FILL".into(); 20]; // ≥20 → the SDC line is live
        g.players[0].deck = vec!["T-FILL".into(); 4]; // §8-1-3 draw + the top-2 mill
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            if e.decision()
                .is_some_and(|d| matches!(d.kind, DecisionKind::Optional { .. }))
                && (true)
            {
                r = e.resume(Answer::Optional(None));
                continue;
            }
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // skip the De-Digivolve box
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                // §16-12: declare the full peel (what the engine used to do on its own).
                DecisionKind::ChooseNumber { max, .. } => e.answer_choice(Answer::Number(max)),
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert_eq!(c.memory, 6 - 4, "the conditional cost-4 SDC line was paid");
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top().map(String::as_str)),
            Some("EX10-074"),
            "Impmon digivolved into Beelzemon ACE"
        );
    }

    #[test]
    fn sdc_unavailable_below_twenty_in_trash() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-IMP"]));
        g.players[0].hand = vec!["EX10-074".into()];
        g.players[0].trash = vec!["T-FILL".into(); 19]; // < 20 → no SDC line
        g.players[0].deck = vec!["T-FILL".into(); 4];
        let mut e = Engine::new(g, &reg);
        // The Lv.3 Impmon doesn't meet the printed Purple·Black Lv.5 line → the digivolve is a no-op.
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(c.memory, 6, "nothing paid");
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top().map(String::as_str)),
            Some("T-IMP"),
            "Impmon stayed (no legal digivolve)"
        );
    }

    // [On Play] mill2_delete: base cap = 6 (with < 10 in trash after the mill). A cost-6 opponent is a
    // legal target; a cost-8 one is NOT.
    #[test]
    fn on_play_mills_two_and_deletes_le6_at_base_cap() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["EX10-074"]));
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()]; // top-2 mill
        g.players[0].trash = vec![]; // trash-after-mill = 2 → cap 6
        g.players[1].battle.push(inst(2, &["T-OPP6"])); // cost 6 — valid
        g.players[1].battle.push(inst(3, &["T-OPP8"])); // cost 8 — invalid at cap 6
        let ans = [Answer::Iids(vec![2])];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX10-074".into()),
            0,
            crate::LiveEvent::InvokedOnPlay { iid: 1 },
            When::OnPlay,
            None,
            None,
            None,
            &ans,
            0,
        );
        let ops = common::flatten_paid(&ctx, mill2_delete(&ctx).expect("no pause"));
        assert!(
            ops.iter()
                .any(|o| matches!(o, crate::OpData::TrashTopDeck { n: 2, .. })),
            "milled 2"
        );
        assert!(
            ops.iter().any(|o| matches!(&(o), crate::OpData::Delete {
                    iid: expected_instance_0
                } if expected_instance_0.eq(&ctx.game.test_reference(2)))),
            "deleted the cost-6"
        );
    }

    // "Then, delete …" is a continuation: step 1 is the mill alone, and the cap counts the trash the
    // continuation finds — never a predicted "deck_len().min(2)" total.
    #[test]
    fn the_cap_counts_the_trash_the_mill_left() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["EX10-074"]));
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()];
        g.players[0].trash = vec!["T-FILL".into(); 10]; // the board the continuation reads → cap 9
        g.players[1].battle.push(inst(3, &["T-OPP8"])); // cost 8 — inside cap 9
        let ans = [Answer::Iids(vec![3])];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX10-074".into()),
            0,
            crate::LiveEvent::InvokedOnPlay { iid: 1 },
            When::OnPlay,
            None,
            None,
            None,
            &ans,
            0,
        );
        let crate::OutcomeData::ThenSequence { ops, then } = mill2_delete(&ctx).expect("no pause")
        else {
            panic!("expected the two-step mill-then-delete shape");
        };
        assert!(
            matches!(
                ops.as_slice(),
                [crate::OpData::TrashTopDeck { player: 0, n: 2 }]
            ),
            "step 1 is the mill alone, got {ops:?}"
        );
        let outcome = then(
            &ctx,
            &crate::AppliedData::test_from_reports(vec![crate::OpReportData::Took]),
        )
        .expect("no pause");
        assert!(
            matches!(outcome, crate::OutcomeData::Sequence(ref o) if matches!(&(o.as_slice()), [crate::OpData::Delete { iid: expected_instance_0 }] if expected_instance_0.eq(&ctx.game.test_reference(3)))),
            "cap 9 admits the cost-8 target, got {outcome:?}"
        );
    }

    // Dynamic cap: with 28 cards in trash the cap is well above 6, so a cost-8 opponent becomes a
    // legal target. REVERT-PROOF vs the base-cap test (cost-8 was rejected there).
    #[test]
    fn cap_scales_with_trash_after_mill() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["EX10-074"]));
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()];
        g.players[0].trash = vec!["T-FILL".into(); 28]; // 28 + 2 milled = 30 → cap 6 + 9 = 15
        g.players[1].battle.push(inst(3, &["T-OPP8"])); // cost 8 — valid at cap 15
        let ans = [Answer::Iids(vec![3])];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX10-074".into()),
            0,
            crate::LiveEvent::InvokedOnPlay { iid: 1 },
            When::OnPlay,
            None,
            None,
            None,
            &ans,
            0,
        );
        let ops = common::flatten_paid(&ctx, mill2_delete(&ctx).expect("no pause"));
        assert!(
            ops.iter().any(|o| matches!(&(o), crate::OpData::Delete {
                    iid: expected_instance_0
                } if expected_instance_0.eq(&ctx.game.test_reference(3)))),
            "cost-8 deletable at the raised cap, got {ops:?}"
        );
    }

    // dedigivolve_by_returning_two: with ≥10 in trash, returning 2 non-Digi-Egg cards to the deck top
    // ＜De-Digivolve 2＞s an opponent Digimon (a Lv.5 over 2 under-cards → down to Lv.3).
    #[test]
    fn dedigivolve_by_returning_two_non_eggs() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["EX10-074"]));
        // Trash: 10 cards, one of them a Digi-Egg (which must NOT be an eligible return card).
        g.players[0].trash = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-EGG".into(),
        ];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        g.players[1]
            .battle
            .push(inst(5, &["T-OPPU3", "T-OPPU4", "T-OPPSTK"])); // Lv.5 over 2 under-cards
        let ans = [
            Answer::Optional(Some(Box::new(Answer::Indices(vec![0, 1])))),
            Answer::Iids(vec![5]),
        ];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX10-074".into()),
            0,
            crate::LiveEvent::InvokedOnPlay { iid: 1 },
            When::OnPlay,
            None,
            None,
            None,
            &ans,
            0,
        ))
        .test_activation();
        let ops = common::flatten_paid(&ctx, CARD.effects[4].test_run(&ctx).expect("no pause"));
        assert!(
            ops.iter().any(|o| matches!(
                o,
                crate::OpData::Simultaneous(crate::SimultaneousData::ReturnTrashToDeck {
                    bottom: false,
                    ..
                })
            )),
            "returned 2 cards to the deck top, got {ops:?}"
        );
        assert!(
            ops.iter()
                .any(|o| matches!(o, crate::OpData::DeDigivolve { iid: 5, max: 2 })),
            "＜De-Digivolve 2＞ on the opponent Digimon, got {ops:?}"
        );
    }

    // §15-7-5: the opponent has no Digimon to ＜De-Digivolve＞, yet the return gate is still offered —
    // and saying yes really puts the 2 cards back on top of the deck.
    #[test]
    fn the_return_gate_is_offered_with_no_opponent_digimon() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 7; // play cost 7
        g.next_iid = 50;
        g.players[0].hand = vec!["EX10-074".into()];
        // 9 plain cards + 1 Digi-Egg = 10; the deck is empty so the mill can't change that count.
        let mut trash = vec!["T-FILL".to_string(); 9];
        trash.push("T-EGG".into());
        g.players[0].trash = (trash).into_iter().map(Into::into).collect();
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
        );
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if d.prompt.processing_label.as_ref() == Some(RETURN_GATE.text()) {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&RETURN_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true))
                }
                DecisionKind::ChooseCards { .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![0, 1]),
                    )
                }
                _ => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Iids(vec![]))
                }
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(saw_gate, "the gate is still offered");
        let c = e.committed();
        assert_eq!(
            c.players[0].deck.len(),
            2,
            "the cost really was paid — 2 trash cards went back on top of the deck"
        );
        assert_eq!(c.players[0].trash.len(), 8);
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was executed — no §15-7-2 line"
        );
    }

    // Q5190 / < 10 in trash: with only 9 trash cards the box does nothing (no gate offered).
    #[test]
    fn dedigivolve_gated_on_ten_in_trash() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["EX10-074"]));
        g.players[0].trash = vec!["T-FILL".into(); 9]; // < 10
        g.players[1].battle.push(inst(5, &["T-OPPU4", "T-OPPSTK"]));
        let ans: [Answer; 0] = [];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX10-074".into()),
            0,
            crate::LiveEvent::InvokedOnPlay { iid: 1 },
            When::OnPlay,
            None,
            None,
            None,
            &ans,
            0,
        ))
        .test_activation();
        assert!(
            matches!(
                CARD.effects[4].test_run(&ctx).expect("no pause"),
                crate::OutcomeData::Nothing
            ),
            "no ＜De-Digivolve＞ box below 10 in trash"
        );
    }
}
