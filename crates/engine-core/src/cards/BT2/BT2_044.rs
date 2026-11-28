//! BT2-044 Tyrannomon（ティラノモン） — Green Digimon, Lv.4, DP 4000, play cost 4, Champion, [Dinosaur], Data.
//! Digivolve: Green Lv.3: Cost 2.
//! Effect: [When Digivolving] Reveal 3 cards from the top of your deck. Add 1 level 5 Digimon card
//!         and 1 green Tamer card among them to your hand. Place the remaining cards at the bottom of
//!         your deck in any order.
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt2_044::GROUP_LEVEL5_DIGIMON;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt2_044::GROUP_GREEN_TAMER;

use crate::decision::prompt::catalog::bt2_044::REVEAL_PROMPT;

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            // The full revealed set in display order (index 0 = top of deck = deck offset 0), so a single
            let eligible_where = |pred: &dyn Fn(&RevealedCard) -> bool| -> Vec<DeckOffset> {
                revealed_offsets_where(&reveal, pred)
            };
            // "Add 1 level 5 Digimon card AND 1 green Tamer card among them" — two disjoint groups, each
            // mandatory when present (none present ⇒ that group adds nothing).
            let groups = vec![
                RevealGroup {
                    label: GroupLabel::Text(GROUP_LEVEL5_DIGIMON.clone()),
                    eligible: eligible_where(&|d| {
                        d.card_type() == CardType::Digimon && d.is_level(5)
                    }),
                    min: 1,
                    max: 1,
                },
                RevealGroup {
                    label: GroupLabel::Text(GROUP_GREEN_TAMER.clone()),
                    eligible: eligible_where(&|d| {
                        d.card_type() == CardType::Tamer
                            && d.printed_colors().contains(&Color::Green)
                    }),
                    min: 1,
                    max: 1,
                },
            ];
            let offsets = ctx.pick_grouped_from_revealed_prompt(&reveal, groups, &REVEAL_PROMPT)?; // chosen indices == deck offsets
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(offsets)],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT2-044",
    name: "ティラノモン",
    card_type: CardType::Digimon,
    form: Form::Champion,
    colors: &[Color::Green],
    attribute: Attribute::Data,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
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
    traits: &[crate::TypeTrait::DINOSAUR],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Digivolving]",
            "【進化時】",
            "【進化時】",
            "【进化时】",
        )),
        text: PromptText::new(
            "[When Digivolving] Reveal 3 cards from the top of your deck. Add 1 level 5 Digimon card and 1 green Tamer card among them to your hand. Place the remaining cards at the bottom of your deck in any order.",
            "【進化時】自分のデッキの上から3枚オープンする。その中のLv.5のデジモンカードと緑のテイマーカード1枚ずつを手札に加える。残ったカードは好きな順番でデッキの下に戻す。",
            "【進化時】從我方卡組最上面翻開3張卡片。將其中Lv.5的數碼寶貝卡和綠色馴獸師卡各1張加入手牌。其餘卡片依任意順序放回卡組下面。",
            "【进化时】翻开我方卡组最上方的3张卡牌。将其中1张Lv.5的数码宝贝卡牌和1张绿色驯兽师卡牌加入手牌。剩余的卡牌可自选顺序放回到卡组最下方。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_digivolving(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // The green Lv.3 base Tyrannomon digivolves from.
    static BASE: CardDef = CardDef {
        number: "T-BASE",
        name: "Basemon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static LV5: CardDef = CardDef {
        number: "T-LV5",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static GREENTAM: CardDef = CardDef {
        number: "T-GT",
        name: "Greentam",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-F",
        name: "Filler",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving]: a Lv.5 Digimon + a green Tamer among the top 3 → both to hand, the filler
    // to the deck bottom (one owned reveal routing op).
    #[test]
    fn digivolving_adds_lv5_and_green_tamer() {
        let reg = Registry::new(vec![&CARD, &BASE, &LV5, &GREENTAM, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 10;
        g.players[0].battle.push(stack_of(1, &["T-BASE"])); // the digivolve base
        g.players[0].hand = vec!["BT2-044".into()];
        // §8-1-3: digivolving draws 1 (the bonus draw) BEFORE `[When Digivolving]` fires, consuming
        // the very top card. So the deck's top card is a filler the bonus draw eats; the NEXT 3
        // (top→down) are the cards Tyrannomon reveals: T-LV5(o0), T-GT(o1), T-F(o2).
        // tail = top: [..bottom.., T-F, T-GT, T-LV5, T-F(bonus-drawn)].
        g.players[0].deck = vec![
            "T-F".into(),
            "T-F".into(),
            "T-GT".into(),
            "T-LV5".into(),
            "T-F".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            target: 1,
            hand_idx: 0,
        });
        assert_eq!(r, StepResult::AwaitDecision);
        assert!(matches!(
            e.decision().map(|d| &d.kind),
            Some(DecisionKind::ChooseGrouped { groups, .. }) if groups.len() == 2
        ));
        r = e.answer_choice(Answer::Indices(vec![0, 1])); // the Lv.5 Digimon + the green Tamer
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-LV5".to_string())
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-GT".to_string())
        );
        assert!(
            c.players[0]
                .deck
                .iter()
                .any(|card| card.number() == &"T-F".to_string()),
            "filler returned to the deck bottom"
        );
        assert!(
            !c.players[0]
                .deck
                .iter()
                .any(|card| card.number() == &"T-LV5".to_string())
        );
    }

    // No green Tamer revealed: only the Lv.5 Digimon group is satisfiable — one card to hand, the
    // rest to the deck bottom.
    #[test]
    fn digivolving_adds_only_lv5_when_no_tamer() {
        let reg = Registry::new(vec![&CARD, &BASE, &LV5, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 10;
        g.players[0].battle.push(stack_of(1, &["T-BASE"]));
        g.players[0].hand = vec!["BT2-044".into()];
        // §8-1-3 bonus draw eats the top filler first; the revealed top 3 are then
        // T-LV5(o0), T-F(o1), T-F(o2) — no Tamer present, so only the Lv.5 group is satisfiable.
        // tail = top: [..bottom.., T-F, T-F, T-LV5, T-F(bonus-drawn)].
        g.players[0].deck = vec!["T-F".into(), "T-F".into(), "T-LV5".into(), "T-F".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = act_with_reveal_order(
            &mut e,
            Action::Digivolve {
                player: 0,
                target: 1,
                hand_idx: 0,
            },
        );
        assert_eq!(r, StepResult::AwaitDecision);
        r = resume_with_reveal_order(&mut e, Answer::Indices(vec![0])); // only the Lv.5 Digimon is eligible
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-LV5".to_string())
        );
        // The 2 revealed fillers (o1, o2) return to the deck bottom; the bonus-drawn filler is in hand.
        assert_eq!(
            c.players[0].deck.iter().filter(|x| *x == "T-F").count(),
            2,
            "both revealed fillers returned to the deck bottom"
        );
    }
}
