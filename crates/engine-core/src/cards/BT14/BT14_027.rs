//! BT14-027 MarineDevimon（マリンデビモン） — Digimon / Blue / Lv.5 / DP 7000 / play 6 / digivolve Blue 3 from Lv.4
//! Traits: Aquabeast · Form Ultimate · Attribute Virus
//! [Effect] [On Play][When Digivolving] Return all level 3 Digimon to the hand.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q2395 — "all level 3 Digimon" includes YOUR OWN level 3 Digimon (mandatory mass return,
//!   both sides).
//!
//! `[On Play]`+`[When Digivolving]` (one body, two self-triggers): a mandatory mass `Op::ReturnToHand`
//! over EVERY field Lv.3 Digimon on BOTH sides (`Filter::any_digimon().max_level(3).min_level(3)`).

use crate::cards::prelude::*;

fn return_all_level3(ctx: &Ctx) -> RunResult {
    // "all level 3 Digimon" — both sides, no choice (Q2395 includes your own).
    let targets = ctx.all_digimons(Filter::any_digimon().min_level(3).max_level(3));
    if targets.is_empty() {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(
        Simultaneous::ReturnToHand { targets }.into_ops(),
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT14-027",
    name: "マリンデビモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(6),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::AQUABEAST],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0, 1],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play][When Digivolving]",
            "【登場時】【進化時】",
            "【登場時】【進化時】",
            "【登场时】【进化时】",
        )),
        text: PromptText::new(
            "[On Play][When Digivolving] Return all level 3 Digimon to the hand.",
            "【登場時】【進化時】Lv.3のデジモン全てを手札に戻す。",
            "【登場時】【進化時】將Lv.3的數碼寶貝全數放回手牌。",
            "【登场时】【进化时】将所有Lv.3的数码宝贝放回到手牌中。",
        ),
    }],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| return_all_level3(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| return_all_level3(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static L3A: CardDef = CardDef {
        number: "T-L3A",
        name: "ThreeA",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static L3B: CardDef = CardDef {
        number: "T-L3B",
        name: "ThreeB",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static L4: CardDef = CardDef {
        number: "T-L4",
        name: "Fourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: every Lv.3 Digimon (both sides) returns to hand; Lv.4+ stay (Q2395).
    #[test]
    fn on_play_returns_all_level3_both_sides() {
        let reg = Registry::new(vec![&CARD, &L3A, &L3B, &L4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT14-027".into()];
        g.players[0].battle.push(inst(1, &["T-L3A"])); // own Lv.3 → returns (Q2395)
        g.players[0].battle.push(inst(2, &["T-L4"])); // own Lv.4 → stays
        g.players[1].battle.push(inst(20, &["T-L3B"])); // opp Lv.3 → returns
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "own Lv.3 returned"
        );
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 2),
            "own Lv.4 stayed"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "opp Lv.3 returned"
        );
        assert!(c.players[0].hand.iter().any(|x| x == "T-L3A"));
        assert!(c.players[1].hand.iter().any(|x| x == "T-L3B"));
    }

    static SRC4B: CardDef = CardDef {
        number: "T-S4B",
        name: "Src4bmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };

    // effects[1] [When Digivolving]: digivolving into MarineDevimon shares the same mass-return body.
    #[test]
    fn when_digivolving_returns_all_level3() {
        let reg = Registry::new(vec![&CARD, &SRC4B, &L3B]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-S4B"]));
        g.players[0].hand = vec!["BT14-027".into()];
        g.players[0].deck = vec!["T-S4B".into()];
        g.players[1].battle.push(inst(20, &["T-L3B"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "the opponent Lv.3 returned via the [When Digivolving] box"
        );
        assert!(c.players[1].hand.iter().any(|x| x == "T-L3B"));
    }
}
