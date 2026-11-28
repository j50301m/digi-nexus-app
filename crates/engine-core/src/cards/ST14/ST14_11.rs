//! ST14-11 Ai & Mako（アイ＆マコト） — Purple Tamer, play cost 3.
//! Effect: [On Play] Reveal the top 4 cards of your deck. Add 1 Digimon card with the [Evil],
//!         [Wizard], or [Demon Lord] trait among them to your hand. Place the rest at the bottom
//!         of your deck in any order.
//!         [Your Turn] When one of your Digimon digivolves into a purple Digimon, by suspending
//!         this Tamer, return 1 card from your hand on top of your deck and gain 1 memory.
//! Inherited: (none)
//! Security: [Security] Play this card without paying the cost.

use crate::card_query::catalog::st14_11 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st14_11::RETURN_HAND;
use crate::decision::prompt::catalog::st14_11::SUSPEND_GATE;

fn evil_wizard_dl_digimon(r: &RevealedCard) -> bool {
    r.is_digimon_card()
        && (r.matches_trait(&query::TRAIT_EXACT_EVIL)
            || r.matches_trait(&query::TRAIT_EXACT_WIZARD)
            || r.matches_trait(&query::TRAIT_EXACT_3))
}

fn on_play(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        4,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let revealed = ctx.revealed(&batch);
            let chosen = pick_one_revealed(ctx, &revealed, evil_wizard_dl_digimon)?;
            let to_hand_offsets: Vec<DeckOffset> = chosen.into_iter().collect();
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(to_hand_offsets)],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

const ON_YOU_DIGIVOLVE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        // [Your Turn] only.
        if ctx.game.turn() != ctx.controller {
            return false;
        }
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // "into a purple Digimon" — the digivolved instance's new top must be purple.
        let Event::Digivolved { iid: dv, .. } = ctx.event.clone() else {
            return false;
        };
        let into_purple =
            top_card_def(ctx.game, ctx.registry, dv).is_some_and(|d| d.has_color(Color::Purple));
        if !into_purple {
            return false;
        }
        // §15-7 cost = "by suspending this Tamer": unavailable if already suspended.
        let suspended = is_suspended(ctx.game, me);
        if suspended {
            return false;
        }

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SUSPEND_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            let mut ops = Vec::new();
            // "return 1 card from your hand on top of your deck" — skipped on an empty hand.
            if !ctx.game.own_hand().is_empty() {
                let picks =
                    ctx.pick_cards_prompt(ctx.controller, CardZone::Hand, 1, 1, &RETURN_HAND)?;
                if let Some(&idx) = picks.first() {
                    ops.push(Op::ReturnHandToDeckTop {
                        player: ctx.controller,
                        index: idx,
                    });
                }
            }
            ops.push(Op::GainMemory {
                player: ctx.controller,
                delta: 1,
            });
            Ok(Outcome::Sequence(ops))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "ST14-11",
    name: "アイ＆マコト",
    card_type: CardType::Tamer,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(3),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Play this card without paying the cost.",
                "【セキュリティ】このカードをコストを支払わずに登場させる。",
                "【安全區】不需耗費消耗值即可登場。",
                "【安防】不支付费用登场此卡牌。",
            ),
        },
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
                "[On Play] Reveal the top 4 cards of your deck. Add 1 Digimon card with the [Evil], [Wizard], or [Demon Lord] trait among them to your hand. Place the rest at the bottom of your deck in any order.",
                "【登場時】自分のデッキの上から4枚オープンする。その中の特徴に「小悪魔型」か「魔人型」か「魔王型」を持つデジモンカード1枚を手札に加える。残りは好きな順番でデッキの下に戻す。",
                "【登場時】從我方卡組最上面翻開4張卡片。將其中1張擁有「小惡魔型」或「魔人型」或「魔王型」特徵的數碼寶貝卡加入手牌。其餘卡片依任意順序放回卡組下面。",
                "【登场时】翻开我方卡组最上方的4张卡牌。将其中1张拥有“小恶魔型”或“魔人型”或“魔王型”特征的数码宝贝卡牌加入手牌。剩余的卡牌可自选顺序放回到卡组最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When one of your Digimon digivolves into a purple Digimon, by suspending this Tamer, return 1 card from your hand on top of your deck and gain 1 memory.",
                "【自分のターン】自分のデジモンが紫のデジモンに進化したとき、このテイマーをレストさせることで、自分の手札1枚をデッキの上に戻し、メモリー+1。",
                "【我方回合】我方數碼寶貝進化成紫色數碼寶貝時，使此馴獸師休息，並將我方1張手牌放回卡組上面，記憶體+1。",
                "【我方的回合】当我方的数码宝贝进化成紫色数码宝贝时，可将此驯兽师转换为休息状态，并将我方的1张手牌放回到卡组最上方，且内存值+1。",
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
        Effect::staged(
            When::WhenYouDigivolve,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_YOU_DIGIVOLVE_STAGES,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCard])),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static WIZD: CardDef = CardDef {
        number: "T-WIZD",
        name: "Wizdmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::WIZARD],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::MACHINE],
        ..CardDef::EMPTY
    };
    static BASE3: CardDef = CardDef {
        number: "T-BASE3",
        name: "Base3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static LV4PURP: CardDef = CardDef {
        number: "T-LV4P",
        name: "Lv4Purp",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        digivolve: &[DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 2,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        }],
        ..CardDef::EMPTY
    };
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Atkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn on_play_reveals_and_adds_matching_digimon() {
        let reg = Registry::new(vec![&CARD, &WIZD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].hand = vec!["ST14-11".into()];
        // Top 4 (last 4 of the Vec) = [T-PLAIN(off0), T-PLAIN(off1), T-PLAIN(off2), T-WIZD(off3)].
        g.players[0].deck = vec![
            "B0".into(),
            "B1".into(),
            "T-PLAIN".into(),
            "T-PLAIN".into(),
            "T-PLAIN".into(),
            "T-WIZD".into(),
        ];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            act_with_reveal_order(&mut e, Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        // Sole matching candidate (T-WIZD) → still prompts; index 0 of the candidate list.
        assert_eq!(
            resume_with_reveal_order(&mut e, Answer::Indices(vec![0])),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(c.players[0].hand.iter().any(|x| x == "T-WIZD")); // added to hand
        assert_eq!(c.players[0].deck.len(), 5); // 6 - 1 to hand
        assert!(
            !c.players[0]
                .deck
                .iter()
                .any(|card| card.number() == &"T-WIZD".to_string())
        ); // left the deck
    }

    #[test]
    fn digivolve_into_purple_returns_hand_card_and_gains_memory() {
        let reg = Registry::new(vec![&CARD, &BASE3, &LV4PURP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].battle.push(stack_of(1, &["ST14-11"])); // Ai & Mako (unsuspended)
        g.players[0].battle.push(stack_of(2, &["T-BASE3"])); // purple Lv.3 base
        g.players[0].hand = vec!["T-LV4P".into(), "RET".into()];
        // Empty deck → the §8-1-3 digivolve draw is a no-op, so the only hand card left is RET.
        let mut e = Engine::new(g, &reg);
        // Digivolve the purple Lv.4 onto the base (cost 2) → Ai & Mako's M5 trigger fires.
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 2,
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Bool(true)),
            StepResult::AwaitDecision
        ); // suspend cost
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle); // return RET
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended
        ); // Tamer paid
        assert_eq!(c.players[0].deck.last().map(|s| s.as_str()), Some("RET")); // returned to top
        // memory 5 - 2 (digivolve cost) + 1 (effect) = 4.
        assert_eq!(c.memory, 4);
    }

    // A blue Lv.4 (from a blue Lv.3) used by the negative test.
    static BLUE4: CardDef = CardDef {
        number: "T-BLUE4",
        name: "Blue4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        digivolve: &[DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 2,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        }],
        ..CardDef::EMPTY
    };

    #[test]
    fn does_not_fire_when_digivolving_into_non_purple() {
        let reg = Registry::new(vec![&CARD, &PLAIN, &BLUE4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].battle.push(stack_of(1, &["ST14-11"]));
        g.players[0].battle.push(stack_of(2, &["T-PLAIN"])); // blue Lv.3 base
        g.players[0].hand = vec!["T-BLUE4".into()];
        let mut e = Engine::new(g, &reg);
        // Digivolve blue onto blue → not purple → no Ai & Mako decision.
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 2,
            }),
            StepResult::Idle
        );
        assert!(
            !e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended
        );
    }

    // Regression: "digivolves into a purple Digimon" is judged by the digivolved
    // Digimon's CURRENT colour. A blue Lv.4 stacked onto a Digimon an effect made purple (§2-2
    // gained colour, Q1728; the buff survives digivolution) IS a purple Digimon — the trigger
    // fires. (The printed read answered "blue" and stayed silent.)
    #[test]
    fn fires_when_digivolving_into_a_digimon_that_is_purple_only_by_effect() {
        let reg = Registry::new(vec![&CARD, &PLAIN, &BLUE4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].battle.push(stack_of(1, &["ST14-11"]));
        let mut base = stack_of(2, &["T-PLAIN"]); // printed BLUE
        base.buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::Purple),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(base);
        g.players[0].hand = vec!["T-BLUE4".into(), "RET".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 2,
            },
            &[Answer::Bool(true), Answer::Indices(vec![0])],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the digivolved Digimon is purple NOW, so the Tamer was offered (and paid)"
        );
        assert_eq!(c.memory, 4); // 5 − 2 + 1
    }

    #[test]
    fn security_plays_for_free() {
        let reg = Registry::new(vec![&CARD, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["T-ATK"])); // attacker
        g.players[1].security = vec!["ST14-11".into()];
        // p1 deck empty → the played Tamer's [On Play] reveal does nothing (no decision).
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["ST14-11".to_string()])
        );
        assert!(c.players[1].trash.is_empty());
    }
}
