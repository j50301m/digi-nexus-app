//! BT3-073 CresGarurumon（クーレスガルルモン） — Black Digimon, Lv.6, DP 11000, play cost 11, Mega, [Beast Knight],
//! Vaccine.
//! Digivolve: Black or Red Lv.5: Cost 4.
//! Effect: ＜Reboot＞ (Unsuspend this Digimon during your opponent's unsuspend phase.)
//!         [When Digivolving] Reveal 1 card from the top of your deck for each Digimon your
//!         opponent has in play. You may play 1 black or red Digimon card with a level of 5 or less
//!         among them without paying its memory cost. Place the remaining cards at the bottom of
//!         your deck in any order.
//! Inherited: (none)
//! Security: (none)
//!
//! Whole-card ownership: two boxes.
//! - Printed ＜Reboot＞ (§16-11): a `Property::Reboot` icon, no triggered effect.
//! - `[When Digivolving]` dynamic-N reveal-then-maybe-play: the reveal count is "1 card for each
//!   Digimon your opponent has in play" (counted at resolution), so it can't use the fixed-`n`
//!   `common::reveal_then_play_one`; the body mirrors that helper (the M-D the owned reveal batch
//!   path: optional labeled "you may play" gate, rest to the deck bottom) with the runtime count.
//!   N == 0 ⇒ reveal nothing (the box still runs harmlessly: no candidates, no play).
//!
//! Two-colour source line (black OR red Lv.5 cost 4) → two alternative `DigivolveReq` lines.

use crate::cards::prelude::*;

/// "1 black or red Digimon card with a level of 5 or less" — the play-from-revealed predicate.
fn black_or_red_le5(c: &impl CardFacts) -> bool {
    c.is_digimon_card()
        && c.is_level_at_most(5)
        && (c.has_color(Color::Black) || c.has_color(Color::Red))
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    // N = "for each Digimon your opponent has in play"; "You may play 1 …" is optional and the
    // rest goes to the deck bottom.
    let n = ctx
        .all_digimons(Filter::opponent_digimon())
        .len()
        .min(u8::MAX as usize) as u8;
    reveal_then_play_one(
        ctx,
        n,
        RevealRest::DeckBottom,
        false,
        black_or_red_le5,
        |_| Ok(Outcome::Sequence(Vec::new())),
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT3-073",
    name: "クーレスガルルモン",
    card_type: CardType::Digimon,
    form: Form::Mega,
    colors: &[Color::Black],
    attribute: Attribute::Data,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 4,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 4,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    traits: &[crate::TypeTrait::BEAST_KNIGHT],
    properties: &[Property::Reboot],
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
            "[When Digivolving] Reveal 1 card from the top of your deck for each Digimon your opponent has in play. You may play 1 black or red Digimon card with a level of 5 or less among them without paying its memory cost. Place the remaining cards at the bottom of your deck in any order.",
            "【進化時】相手のデジモン1体ごとに、自分のデッキの上から1枚オープンする。その中の黒か赤のLv.5以下のデジモンカード1枚をコストを支払わずに登場できる。残ったカードは好きな順番でデッキの下に戻す。",
            "【進化時】對方每有1隻數碼寶貝，從我方卡組最上面翻開1張卡片。其中1張黑色或紅色的Lv.5以下數碼寶貝卡不需耗費消耗值即可登場。其餘卡片依任意順序放回卡組下面。",
            "【进化时】对方场上每存在1只数码宝贝，从我方的卡组最上方翻开1张卡牌。可以不支付费用登场其中1张黑色或红色等级不高于Lv.5的数码宝贝卡牌。剩余的卡牌可自选顺序放回到卡组最下方。",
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

    static BASE: CardDef = CardDef {
        number: "T-BASE",
        name: "Basemon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static PLAYABLE: CardDef = CardDef {
        number: "T-PLAY",
        name: "Playmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-F",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn printed_reboot() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["BT3-073"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Reboot));
    }

    // [When Digivolving]: opponent has 2 Digimon → reveal 2; play the black Lv.4 for free; the
    // other revealed card goes to the deck bottom.
    #[test]
    fn reveals_n_equals_opponent_digimon_and_plays_one() {
        let reg = Registry::new(vec![&CARD, &BASE, &PLAYABLE, &OPP, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-BASE"])); // the digivolve base
        g.players[0].hand = vec!["BT3-073".into()];
        // Opponent has 2 Digimon → N = 2.
        g.players[1].battle = vec![inst(10, &["T-OPP"]), inst(11, &["T-OPP"])];
        // §8-1-3 bonus draw eats the very top filler; the revealed top 2 are T-PLAY(o0), T-F(o1).
        g.players[0].deck = vec!["T-F".into(), "T-F".into(), "T-PLAY".into(), "T-F".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-PLAY")),
            "the black Lv.4 was played for free"
        );
        // The other revealed card (T-F) went to the deck bottom, not the hand/trash.
        assert!(
            c.players[0]
                .deck
                .iter()
                .any(|card| card.number() == &"T-F".to_string())
        );
        assert!(c.players[0].trash.is_empty());
    }

    // [When Digivolving]: opponent has 0 Digimon → reveal 0, no play, no panic.
    #[test]
    fn reveals_nothing_when_opponent_has_no_digimon() {
        let reg = Registry::new(vec![&CARD, &BASE, &PLAYABLE, &OPP, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-BASE"]));
        g.players[0].hand = vec!["BT3-073".into()];
        g.players[0].deck = vec!["T-F".into(), "T-PLAY".into()]; // §8-1-3 draw eats one
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::Idle,
            "N = 0 → no reveal, no decision"
        );
    }

    #[test]
    fn two_digivolve_lines() {
        assert_eq!(CARD.digivolve.len(), 2);
        assert_eq!(CARD.digivolve[0].colors, &[Color::Black][..]);
        assert_eq!(CARD.digivolve[1].colors, &[Color::Red][..]);
        assert!(
            CARD.digivolve
                .iter()
                .all(|d| d.cost == 4 && d.level == Some(5))
        );
    }
}
