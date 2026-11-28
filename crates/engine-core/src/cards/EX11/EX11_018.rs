//! EX11-018 Ryugumon（リュウグウモン） — Digimon / Blue / Lv.6 / DP 12000 / play cost 11 / Mega / Data /
//!   [Mollusk]/[LIBERATOR].
//! Digivolve: Blue Lv.5: Cost 3.
//! [Effect]
//!   ＜Evade＞ ＜Decode (Lv.5 or lower w/[Aqua]/[Sea Animal] in any trait)＞
//!   [On Play] [When Digivolving] [When Attacking] [Once Per Turn] By placing 1 Digimon card with
//!     [Aqua] or [Sea Animal] in any of its traits from your hand as this Digimon's bottom digivolution
//!     card, 1 of your Digimon unsuspends.
//!   [All Turns] [Once Per Turn] When effects add to this Digimon's digivolution cards, return 1 of
//!     your opponent's Digimon with as many or fewer digivolution cards as this Digimon to the bottom
//!     of the deck.
//!   (Rule) Trait: Has [Aquatic] Type.
//! [Inherited] (none — a Lv.6 Mega prints no inherited box)
//! [Security] (none)
//!
//! References: Q6515, Q6516, §15-7, §16-22, §16-36, §4-23.

use crate::cards::prelude::*;

static DEC: DecodeSpec = DecodeSpec {
    trait_fragments: &["水棲"],
    level: Some(5),
    level_or_lower: true,
    ..DecodeSpec::EMPTY
};

use crate::decision::prompt::catalog::ex11_018::PLACE_GATE;
use crate::decision::prompt::catalog::ex11_018::PLACE_PICK;
use crate::decision::prompt::catalog::ex11_018::RETURN_PICK;
use crate::decision::prompt::catalog::ex11_018::UNSUSPEND_PICK;

/// "1 Digimon card with [Aqua] or [Sea Animal] in any of its traits" — the placement cost predicate
/// ("[Aqua]" = the [Aquatic] Type category, DB trait "Aquatic"). No level restriction.
fn aqua_or_sea(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && has_aqua_trait(&d, &crate::card_query::catalog::ex11_018::TRAIT_CONTAINS_1)
}

/// `[On Play][When Digivolving][When Attacking][OPT]`: by placing 1 [Aqua]/[Sea Animal] hand Digimon
/// as this Digimon's bottom dvc, 1 of your Digimon unsuspends.
static PLACE_THEN_UNSUSPEND_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(_me) = ctx.self_iid.clone() else {
            return false;
        };
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PLACE_GATE),
        payment: CostPlan::One(CostPart::PlaceOwnHandUnderSelf {
            accept: aqua_or_sea,
            bottom: true,
            prompt: &PLACE_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            // §15-7-2 / §15-8-3-7: the pool is read, and chosen from, on the post-cost board.
            let own_digimon = ctx.all_digimons(Filter::your_digimon());
            if own_digimon.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let Some(target) = ctx
                .pick_from_iids_prompt(own_digimon, 1, 1, &UNSUSPEND_PICK)?
                .first()
                .cloned()
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: target }]))
        }),
    }),
};

/// `[All Turns][OPT]` (`When::WhenUnderPlaced`, self-keyed): when effects add to this Digimon's dv
/// cards, return 1 opponent Digimon whose dv-card count is ≤ this Digimon's dv-card count to the
/// bottom of the deck.
fn on_dvc_added_return(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "this Digimon's digivolution cards" — only fire for OUR own stack (self-keyed).
    if let Event::UnderPlaced { host, .. } = ctx.event.clone() {
        if host != me {
            return Ok(Outcome::Nothing);
        }
    } else {
        return Ok(Outcome::Nothing);
    }
    // "as many or fewer digivolution cards as this Digimon" — the comparison uses THIS Digimon's
    // current dv-card count (read after the placement that fired the event).
    let my_dv = digivolution_card_count(ctx.game, me);
    let opp = 1 - ctx.controller;
    let cands: Vec<Iid> = ctx
        .game
        .battle(opp)
        .filter(|inst| {
            top_card_def(ctx.game, ctx.registry, inst.iid()).is_some_and(|d| d.is_digimon())
                && digivolution_card_count(ctx.game, inst.iid()) <= my_dv
        })
        .map(|inst| inst.iid())
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(target) = ctx
        .pick_from_iids_prompt(cands, 1, 1, &RETURN_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ReturnToDeckBottom {
        iid: target,
        top: false,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX11-018",
    name: "リュウグウモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(11),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(5),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::MOLLUSK, crate::TypeTrait::LIBERATOR],
    rule_traits: &["水棲型"],
    properties: &[Property::Evade, Property::Decode { spec: &DEC }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving] [When Attacking] [Once Per Turn]",
                "【登場時】【進化時】【アタック時】[ターンに1回]",
                "【登場時】【進化時】【攻擊時】［每回合1次］",
                "【登场时】【进化时】【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] [When Attacking] [Once Per Turn] By placing 1 Digimon card with [Aqua] or [Sea Animal] in any of its traits from your hand as this Digimon's bottom digivolution card, 1 of your Digimon unsuspends.",
                "【登場時】【進化時】【アタック時】[ターンに1回]自分の手札から、特徴に「水棲」を含むデジモンカード1枚をこのデジモンの進化元の下に置くことで、自分のデジモン1体をアクティブにする。",
                "【登場時】【進化時】【攻擊時】［每回合1次］從我方手牌中，將1張含有「水棲」特徵的數碼寶貝卡放置在此數碼寶貝的進化元下面，並將我方1隻數碼寶貝置為活動狀態。",
                "【登场时】【进化时】【攻击时】[每回合1次]可从我方的手牌中，将1张特征中包含“水栖”的数码宝贝卡牌置于此数码宝贝的进化源最下方，并将我方的1只数码宝贝转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When effects add to this Digimon's digivolution cards, return 1 of your opponent's Digimon with as many or fewer digivolution cards as this Digimon to the bottom of the deck.",
                "【お互いのターン】[ターンに1回]このデジモンの進化元が効果で増えたとき、進化元枚数がこのデジモン以下の相手のデジモン1体をデッキの下に戻す。",
                "【雙方回合】［每回合1次］此數碼寶貝的進化元因效果而增加時，將對方1隻進化元卡張數少於等於此數碼寶貝的數碼寶貝放回卡組下面。",
                "【双方的回合】[每回合1次]当此数码宝贝的进化源因效果而增加时，将对方1只进化源张数不多于此数码宝贝进化源张数的数码宝贝放回到其卡组最下方。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WhenPlayedDigivolvingOrAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &PLACE_THEN_UNSUSPEND_STAGES,
            },
        ),
        Effect::new(
            When::WhenUnderPlaced,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_dvc_added_return(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static AQUA: CardDef = CardDef {
        number: "T-AQ",
        name: "Aquamon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::AQUATIC],
        ..CardDef::EMPTY
    };
    static LANDMON: CardDef = CardDef {
        number: "T-LAND",
        name: "Landmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::BEAST], // neither [Aquatic] nor [Sea Animal] → not a legal cost
        ..CardDef::EMPTY
    };
    static UNDER: CardDef = CardDef {
        number: "T-U",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    // A Tamer whose `[Main]` places its own controller's hand card under host iid 1 —
    // `[When effects add dv cards]` test idiom (mirrors EX10-042's `STACKER`).
    static STACKER: CardDef = CardDef {
        number: "T-STACK",
        name: "Stackermon",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(1),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::PlaceHandCardUnderAsDigivolution {
                            host: ctx.game.test_reference(1),
                            hand_index: 0,
                            bottom: true,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn suspended(iid: crate::Iid, cards: &[&str]) -> Instance {
        let mut i = inst(iid, cards);
        i.suspended = true;
        i
    }

    // [On Play][OPT] engine-driven: place an [Aqua]/[Sea Animal] hand Digimon as bottom dv, then
    // unsuspend a friendly Digimon. Revert-proof: the [Beast] hand card is never offered (only 1
    // candidate is presented, and it is the [Aquatic] one).
    #[test]
    fn on_play_engine_place_then_unsuspends_own_digimon() {
        let reg = Registry::new(vec![&CARD, &AQUA, &LANDMON, &UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10; // the clamp ceiling (play cost 11 still exceeds it; a legal play never needs
        // memory sufficiency — see `Reader::can_play_from_hand`)
        g.next_iid = 40;
        // A suspended friendly Digimon to unsuspend.
        g.players[0].battle.push(suspended(2, &["T-U"]));
        // Hand: Ryugumon itself + an [Aquatic] card (legal cost) + a [Beast] card (not legal).
        g.players[0].hand = vec!["EX11-018".into(), "T-AQ".into(), "T-LAND".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[
                Answer::Indices(vec![0]), // pay the placement cost
                Answer::Indices(vec![0]), // the only candidate: the [Aquatic] hand card
                Answer::Iids(vec![2]),    // unsuspend the friendly Digimon
            ],
        );
        let c = e.committed();
        let ryugumon = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("EX11-018"))
            .expect("Ryugumon is on the field");
        assert!(
            ryugumon.stack().contains(&"T-AQ".to_string()),
            "the [Aqua] hand card became the bottom digivolution card, got {:?}",
            ryugumon.stack()
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-LAND".to_string()),
            "the [Beast] hand card was never a legal placement cost, so it stayed"
        );
        let unsuspended = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("the friendly Digimon is still on the board");
        assert!(
            !unsuspended.suspended,
            "the friendly Digimon was unsuspended"
        );
    }

    // The placement is a §15-7 COST: with no [Aqua]/[Sea Animal] card in hand it is unpayable, so the
    // whole box is skipped and the engine asks NOTHING (the empty script is the assertion). Exactly
    // one variable differs from the positive test above: the [Aquatic] hand card is gone, leaving
    // only the [Beast] one. (restored.)
    #[test]
    fn on_play_skipped_when_no_aqua_hand_card() {
        let reg = Registry::new(vec![&CARD, &AQUA, &LANDMON, &UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].battle.push(suspended(2, &["T-U"])); // a benefit target still exists
        g.players[0].hand = vec!["EX11-018".into(), "T-LAND".into()]; // only a [Beast] card
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::PlayFromHand { player: 0, idx: 0 }, &[]);
        let c = e.committed();
        let ryugumon = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("EX11-018"))
            .expect("Ryugumon is on the field");
        assert_eq!(
            ryugumon.stack(),
            vec!["EX11-018".to_string()],
            "nothing was placed under it, got {:?}",
            ryugumon.stack()
        );
        assert_eq!(
            c.players[0].hand,
            vec!["T-LAND".to_string()],
            "the [Beast] card is not a legal cost, so it stayed in hand"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| i.suspended),
            "the unsuspend never happened — the cost was unpayable"
        );
    }

    // [All Turns][OPT] engine-driven: a helper Tamer's `[Main]` adds a dv card to Ryugumon (host iid
    // 1), which then returns an opponent Digimon whose dv-card count is ≤ Ryugumon's OWN (now 1).
    // REVERT-PROOF on the dv-count comparison: the higher-dv opponent Digimon is asserted to be
    // absent from the OFFERED list, not merely left alive — dropping the `<= my_dv` clause widens
    // the options and reddens this test. (Asserting only "iid 11 survives" would not: the script
    // picks iid 10 either way.)
    #[test]
    fn when_under_placed_engine_returns_opp_with_le_dv_count() {
        let reg = Registry::new(vec![&CARD, &STACKER, &UNDER, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX11-018"])); // Ryugumon, host iid 1
        g.players[0].battle.push(inst(2, &["T-STACK"]));
        g.players[0].hand = vec!["T-U".into()]; // the material the Tamer places under host 1
        // Opponent low-dv Digimon (1 dv card ≤ Ryugumon's post-placement 1) — a legal target.
        g.players[1].battle.push(inst(10, &["T-U", "T-OPP"]));
        // Opponent high-dv Digimon (3 dv cards > 1) — NOT a target.
        g.players[1]
            .battle
            .push(inst(11, &["T-U", "T-U", "T-U", "T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut offered: Vec<crate::Iid> = Vec::new();
        act_scripted_with(
            &mut e,
            Action::ActivateMain { iid: 2 },
            &[Answer::Iids(vec![10])],
            |d| {
                if let DecisionKind::ChooseDigimon { options, .. } = &d.kind {
                    offered = options.clone();
                }
            },
        );
        assert_eq!(
            offered,
            vec![10],
            "only the opponent Digimon with ≤ Ryugumon's own digivolution-card count is offered — \
             the 3-dv one is EXCLUDED, not merely unchosen"
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the ≤dv opponent Digimon was returned to the bottom of its owner's deck"
        );
        assert_eq!(
            c.players[1].deck.first().map(|card| card.as_str()),
            Some("T-OPP"),
            "T-OPP landed at the deck bottom, got {:?}",
            c.players[1].deck
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the higher-dv opponent Digimon was never a candidate, so it survives"
        );
    }

    // "when effects add to THIS Digimon's digivolution cards": the very same placement, aimed at a
    // DIFFERENT instance (host iid 1 is a plain ally, Ryugumon sits at iid 3), fires nothing. Only
    // the host differs from the test above; a legal return target is deliberately on the board, so
    // the empty script is what proves nothing was offered.
    //
    // NOT revert-proof on this card's `host != me` line, and it cannot be: `Event::UnderPlaced` is
    // SUBJECT-KEYED to the host, so the engine never delivers it to a non-host `WhenUnderPlaced` in
    // the first place (deleting the card's check leaves this test green — measured,). What
    // this test does guard is the player-visible behaviour end to end: an ally's stack growing must
    // not bounce an opponent's Digimon.
    #[test]
    fn when_under_placed_ignores_other_host() {
        let reg = Registry::new(vec![&CARD, &STACKER, &UNDER, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-U"])); // the placement host — NOT Ryugumon
        g.players[0].battle.push(inst(2, &["T-STACK"]));
        g.players[0].battle.push(inst(3, &["T-U", "EX11-018"])); // Ryugumon, 1 dv card
        g.players[0].hand = vec!["T-U".into()];
        // A perfectly legal return target (1 dv card ≤ Ryugumon's 1) — it must survive untouched.
        g.players[1].battle.push(inst(10, &["T-U", "T-OPP"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::ActivateMain { iid: 2 }, &[]);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.stack().len() == 2),
            "the dv card really did land — on the OTHER instance"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "Ryugumon's box did not fire for someone else's digivolution cards"
        );
        assert!(
            c.players[1].deck.is_empty(),
            "nothing was returned to the deck, got {:?}",
            c.players[1].deck
        );
    }
}
