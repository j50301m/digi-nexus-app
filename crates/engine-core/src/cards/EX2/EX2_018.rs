//! EX2-018 MarineAngemon（マリンエンジェモン） — Digimon / Blue·Yellow / Lv.6 / DP 11000 / play 11 /
//!   digivolve Blue·Yellow 4 from Lv.5 / Mega / Vaccine / [Fairy].
//! [Effect] [On Play] For each of your opponent's Digimon with no digivolution cards,
//!   ＜Recovery +1 (Deck)＞. (Place the top card of your deck on top of your security stack.) This
//!   effect can't increase the number of cards in your security stack to 6 or more.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q3304 — with 5 cards already in security, this effect adds 0 ("6 or more" is the hard cap;
//!   it can only raise the stack to 5 or fewer).
//!
//! - dual-colour digivolve line: ONE `DigivolveReq { colors: &[Blue, Yellow] }` — the matcher is OR
//!   over the listed colours (§4-24), so a Blue OR Yellow Lv.5 source qualifies.
//! - `[On Play]` (`When::OnPlay` + `ActiveAt::Top`): count opponent FIELD Digimon with 0
//!   digivolution cards (`Filter::opponent_digimon().max_digivolution_cards(0)`), then place that
//!   many deck-top cards onto YOUR security — but CAPPED so the post-recovery stack never reaches 6
//!   (Q3304): `n = min(count, 5 − current_security)`, floored at 0. `Op::ToSecurityFromDeck`.

use crate::cards::prelude::*;

fn on_play(ctx: &Ctx) -> RunResult {
    let count = ctx
        .all_digimons(Filter::opponent_digimon().max_digivolution_cards(0))
        .len();
    let current = ctx.game.security_len(ctx.controller);
    // "can't increase … to 6 or more" — the stack may reach 5 at most.
    let headroom = 5usize.saturating_sub(current);
    let n = count.min(headroom);
    if n == 0 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::ToSecurityFromDeck {
        player: ctx.controller,
        n: n as u8,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX2-018",
    name: "マリンエンジェモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::FAIRY],
    effect_texts: &[EffectText {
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
            "[On Play] For each of your opponent's Digimon with no digivolution cards, ＜Recovery +1 (Deck)＞. (Place the top card of your deck on top of your security stack.) This effect can't increase the number of cards in your security stack to 6 or more.",
            "【登場時】進化元を持たない相手のデジモン1体ごとに、≪リカバリー+1《デッキ》≫（自分のデッキの上からカードを1枚セキュリティの上に置く）。この効果でセキュリティは6枚以上にならない。",
            "【登場時】對方每有1隻未持有進化元的數碼寶貝，《復活+1《卡組》》（從我方卡組最上面取1張卡片放在安全區上）。安全區的卡片張數不會因此效果而多於6張。",
            "【登场时】对方场上每存在1只没有进化源的数码宝贝，《恢复+1〈卡组〉》（将我方卡组最上方的1张卡牌置于安防区最上方）。通过此效果无法使安防卡牌变为6张或更多。",
        ),
    }],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_play(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BARE: CardDef = CardDef {
        number: "T-BARE",
        name: "Baremon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static UNDER: CardDef = CardDef {
        number: "T-UND",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn reg() -> Registry {
        Registry::new(vec![&CARD, &BARE, &UNDER, &FILL])
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 11;
        g.next_iid = 50;
        g.players[0].hand = vec!["EX2-018".into()];
        g.players[0].deck = vec!["T-FILL".into(); 8];
        g
    }

    // Two bare opponent Digimon (0 under-cards) + one with an under-card → recovery = 2.
    #[test]
    fn recovers_one_per_bare_opponent() {
        let reg = reg();
        let mut g = game();
        g.players[1].battle = vec![
            inst(10, &["T-BARE"]),
            inst(11, &["T-BARE"]),
            inst(12, &["T-UND", "T-BARE"]), // has a digivolution card → not counted
        ];
        let sec_before = g.players[0].security.len();
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
        );
        while r == StepResult::AwaitDecision {
            r = crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true));
        }
        assert_eq!(
            e.committed().players[0].security.len(),
            sec_before + 2,
            "one recovery per bare opponent Digimon"
        );
    }

    // Q3304: already at 5 security → the cap adds 0.
    #[test]
    fn capped_at_five_adds_nothing() {
        let reg = reg();
        let mut g = game();
        g.players[0].security = vec!["T-FILL".into(); 5];
        g.players[1].battle = vec![inst(10, &["T-BARE"]), inst(11, &["T-BARE"])];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(
            e.committed().players[0].security.len(),
            5,
            "no recovery past 5"
        );
    }

    // At 4 security with 3 bare opponents, only 1 card may be added (cap to 5).
    #[test]
    fn partial_recovery_respects_cap() {
        let reg = reg();
        let mut g = game();
        g.players[0].security = vec!["T-FILL".into(); 4];
        g.players[1].battle = vec![
            inst(10, &["T-BARE"]),
            inst(11, &["T-BARE"]),
            inst(12, &["T-BARE"]),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(e.committed().players[0].security.len(), 5, "only up to 5");
    }
}
