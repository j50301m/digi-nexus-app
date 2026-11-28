//! BT7-056 Dorumon（ドルモン） — Black Digimon, Lv.3, DP 1000, play cost 3, Rookie, [Beast]/[X-Antibody], Data.
//! Digivolve: Black Lv.2: Cost 0.
//! Effect: [On Play] Reveal the top 3 cards of your deck. Add 1 card with [X-Antibody] in its traits
//!         and 1 [Kota Domoto] among them to your hand. Place the remaining cards at the bottom of
//!         your deck in any order.
//! Inherited: [Your Turn][Once Per Turn] When one of your effects places a digivolution card under
//!            this Digimon, gain 1 memory.
//! Security: (none)
//!
//! References: Q1601, Q1602, Q1603, Q1604.

use crate::card_query::catalog::bt7_056 as query;
use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt7_056::GROUP_X_ANTIBODY_TRAIT;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt7_056::GROUP_KOTA_DOMOTO;

use crate::decision::prompt::catalog::bt7_056::REVEAL_PROMPT;

fn on_play(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            let eligible_where = |pred: &dyn Fn(&RevealedCard) -> bool| -> Vec<DeckOffset> {
                revealed_offsets_where(&reveal, pred)
            };
            let groups = vec![
                RevealGroup {
                    label: GroupLabel::Text(GROUP_X_ANTIBODY_TRAIT.clone()),
                    eligible: eligible_where(&|d| {
                        crate::card_query::catalog::bt7_056::TRAIT_EXACT_1.matches(&d)
                    }),
                    min: 1,
                    max: 1,
                },
                RevealGroup {
                    label: GroupLabel::Text(GROUP_KOTA_DOMOTO.clone()),
                    eligible: eligible_where(&|d| d.matches_name(&query::NAME_EXACT_1)),
                    min: 1,
                    max: 1,
                },
            ];
            let offsets = ctx.pick_grouped_from_revealed_prompt(&reveal, groups, &REVEAL_PROMPT)?;
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(offsets)],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

fn when_under_placed(ctx: &Ctx) -> RunResult {
    let Some(self_iid) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    // "When ONE OF YOUR EFFECTS places a digivolution card under THIS Digimon." Q1603: one memory
    // regardless of how many cards the single placement put under it (the trigger fires once).
    match ctx.event.clone() {
        Event::UnderPlaced { host, by, .. } if host == self_iid && by == ctx.controller => {
            Ok(Outcome::Sequence(vec![Op::GainMemory {
                player: ctx.controller,
                delta: 1,
            }]))
        }
        _ => Ok(Outcome::Nothing),
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT7-056",
    name: "ドルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(2),
        cost: 0,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::BEAST, crate::TypeTrait::X_ANTIBODY],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] Reveal the top 3 cards of your deck. Add 1 card with [X-Antibody] in its traits and 1 [Kota Domoto] among them to your hand. Place the remaining cards at the bottom of your deck in any order.",
                "【登場時】自分のデッキの上から3枚オープンする。その中の特徴に「X抗体」を持つカードと「堂本コータ」1枚ずつを手札に加える。残ったカードは好きな順番でデッキの下に戻す。",
                "【登場時】從我方卡組最上面翻開3張卡片。將其中擁有「X抗體」特徵的卡片和「堂本光太」各1張加入手牌。其餘卡片依任意順序放回卡組下面。",
                "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张拥有“X抗体”特征的卡牌和1张“堂本光太”加入手牌。剩余的卡牌可自选顺序放回到卡组最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-r1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】［ターンに1回］",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When one of your effects places a digivolution card under this Digimon, gain 1 memory.",
                "【自分のターン】［ターンに1回］自分の効果でこのデジモンの進化元が増えたとき、メモリーを+1する。",
                "【我方回合】［每回合1次］因我方的效果增加此數碼寶貝的進化元時，記憶體+1。",
                "【我方的回合】[每回合1次]当此数码宝贝的进化源因我方的效果而增加时，内存值+1。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play(ctx),
            },
        ),
        Effect::new(
            When::WhenUnderPlaced,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1, // [Once Per Turn]
                condition: None,
                run: |ctx| when_under_placed(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static XANTI: CardDef = CardDef {
        number: "T-XAN",
        name: "Xantimon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::BEAST, crate::TypeTrait::X_ANTIBODY],
        ..CardDef::EMPTY
    };
    static KOTA: CardDef = CardDef {
        number: "T-KOTA",
        name: "堂本コータ",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A host for the inherited [Your Turn] test, and a source to place under it.
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static SRC: CardDef = CardDef {
        number: "T-SRC",
        name: "Srcmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // An actor whose [Main] places iid 20 (SRC) under iid 10 (the Dorumon-carrying host).
    static PLACER: CardDef = CardDef {
        number: "T-PLACER",
        name: "Placermon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |_ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::PlaceUnderAsDigivolution {
                            source: _ctx.game.test_reference(20),
                            host: _ctx.game.test_reference(10),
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

    fn game_with_deck(deck: &[&str]) -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        g.players[0].hand = vec!["BT7-056".into()];
        g.players[0].deck = deck
            .iter()
            .rev()
            .map(|c| c.to_string())
            .map(Into::into)
            .collect();
        g
    }

    // [On Play]: add 1 [X-Antibody]-trait card AND 1 [Kota Domoto].
    #[test]
    fn on_play_adds_xantibody_and_kota() {
        let reg = Registry::new(vec![&CARD, &XANTI, &KOTA, &FILLER]);
        // Top 3 = XANTI (offset0), KOTA (offset1), FILLER (offset2).
        let g = game_with_deck(&["T-XAN", "T-KOTA", "T-FILL"]);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0, 1])),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-XAN"),
            "[X-Antibody] card added"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-KOTA"),
            "[Kota Domoto] added"
        );
        assert_eq!(
            c.players[0].deck.first().map(|card| card.number()),
            Some(&"T-FILL".to_string()),
            "rest to deck bottom"
        );
    }

    // Q1601: only one group present (just [Kota Domoto]) → still add that one.
    #[test]
    fn on_play_adds_only_kota_when_no_xantibody() {
        let reg = Registry::new(vec![&CARD, &KOTA, &FILLER]);
        let g = game_with_deck(&["T-KOTA", "T-FILL", "T-FILL"]);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            act_with_reveal_order(&mut e, Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            resume_with_reveal_order(&mut e, Answer::Indices(vec![0])),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(c.players[0].hand.iter().any(|x| x == "T-KOTA"));
        assert!(!c.players[0].hand.iter().any(|x| x == "T-XAN"));
    }

    // inherited [Your Turn][Once Per Turn]: an effect placing a digivolution card under a host that
    // has Dorumon in its stack gains 1 memory.
    #[test]
    fn under_placed_gains_one_memory() {
        let reg = Registry::new(vec![&CARD, &HOST, &SRC, &PLACER]);
        let mut g = Game::new();
        g.turn = 0; // [Your Turn]
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 40;
        // iid 10: host with Dorumon as a digivolution card (so the inherited box is live).
        g.players[0].battle.push(inst(10, &["BT7-056", "T-HOST"]));
        g.players[0].battle.push(inst(20, &["T-SRC"])); // the source to place under it
        g.players[0].battle.push(inst(30, &["T-PLACER"])); // the [Main] actor
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 30 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // SRC's top was placed under the host (Q1604: when Dorumon ITSELF or another card is placed,
        // the inherited box fires — here a separate SRC card).
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("host");
        assert!(
            host.stack().contains(&"T-SRC".to_string()),
            "SRC placed under the host"
        );
        assert_eq!(
            crate::memory_from(c, 0),
            1,
            "[Your Turn] under-placed gained 1 memory"
        );
    }

    // "one of YOUR effects": a placement under p0's host driven by the OPPONENT's (p1's) effect must
    // NOT gain p0 memory — the `by == controller` gate. Here p1's PLACER (iid 30, p1) places its own
    // SRC (iid 20, p1) under p0's Dorumon-carrying host (iid 10) — `by` (p1) ≠ the host controller
    // (p0), so the inherited box stays silent. (Reverting the `by == controller` gate gains p0 1.)
    #[test]
    fn under_placed_by_opponent_effect_gains_nothing() {
        let reg = Registry::new(vec![&CARD, &HOST, &SRC, &PLACER]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn — p1 activates its own [Main]
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 0;
        g.next_iid = 40;
        // p0's host carries Dorumon (the inherited box).
        g.players[0].battle.push(inst(10, &["BT7-056", "T-HOST"]));
        // p1's source + placer — the PLACER places iid 20 under iid 10 (p0's host).
        g.players[1].battle.push(inst(20, &["T-SRC"]));
        g.players[1].battle.push(inst(30, &["T-PLACER"]));
        let p0_mem_before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 30 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // The placement happened (SRC is under p0's host) but p0 gained NO memory (opponent's effect).
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("host");
        assert!(
            host.stack().contains(&"T-SRC".to_string()),
            "SRC placed under p0's host"
        );
        assert_eq!(
            crate::memory_from(c, 0),
            p0_mem_before,
            "an OPPONENT's effect placing the card gains p0 nothing (by != controller)"
        );
    }
}
