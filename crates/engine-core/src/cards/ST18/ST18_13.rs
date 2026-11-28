//! ST18-13 Eaglemon（クロスモン） — Green Digimon, Lv.6, DP 12000, play cost 12, Mega, [Giant Bird], Vaccine.
//! Digivolve: Green Lv.5: Cost 4.
//! Effect: ＜Fortitude＞ (When this Digimon with digivolution cards is deleted, play this card
//!         without paying the cost.)
//!         [On Play] [When Digivolving] Return 1 of your opponent's suspended Digimon to the hand.
//! Inherited: (none)
//! Security: (none)
//!
//! - properties: ＜Fortitude＞ (§16-27, V2) — the engine-fixed replay (covered by ST18-02's test).
//! - effects[0]/[1] (`When::OnPlay` + `When::WhenDigivolving`): return 1 of the opponent's SUSPENDED
//!   Digimon (`Filter::suspended(true)`) to the hand (`Op::ReturnToHand`) — mandatory when one exists.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st18_13::RETURN_PROMPT;

fn return_opponent_suspended(ctx: &Ctx) -> RunResult {
    let target = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().suspended(true),
        false,
        &RETURN_PROMPT,
    )?;
    Ok(match target {
        Some(iid) => Outcome::Sequence(vec![Op::ReturnToHand { iid }]),
        None => Outcome::Nothing,
    })
}

pub static CARD: CardDef = CardDef {
    number: "ST18-13",
    name: "クロスモン",
    card_type: CardType::Digimon,
    form: Form::Mega,
    colors: &[Color::Green],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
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
    }],
    traits: &[crate::TypeTrait::GIANT_BIRD],
    properties: &[Property::Fortitude],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0, 1],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play] [When Digivolving]",
            "【登場時】【進化時】",
            "【登場時】【進化時】",
            "【登场时】【进化时】",
        )),
        text: PromptText::new(
            "[On Play] [When Digivolving] Return 1 of your opponent's suspended Digimon to the hand.",
            "【登場時】【進化時】レスト状態の相手のデジモン1体を手札に戻す。",
            "【登場時】【進化時】將對方1隻休息狀態的數碼寶貝放回手牌。",
            "【登场时】【进化时】将对方1只休息状态的数码宝贝放回到其手牌中。",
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
                run: |ctx| return_opponent_suspended(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| return_opponent_suspended(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SUSP: CardDef = CardDef {
        number: "T-SUS",
        name: "Suspmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static UNSUSP: CardDef = CardDef {
        number: "T-UNS",
        name: "Unsmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    #[test]
    fn on_play_returns_only_a_suspended_opponent_digimon() {
        let reg = Registry::new(vec![&CARD, &SUSP, &UNSUSP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 12;
        g.next_iid = 10;
        g.players[0].hand = vec!["ST18-13".into()];
        g.players[1].battle = vec![inst(2, &["T-SUS"], true), inst(3, &["T-UNS"], false)];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&2),
                        "the suspended opponent Digimon is a target"
                    );
                    assert!(
                        !options.contains(&3),
                        "an UNsuspended opponent Digimon is not"
                    );
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 2),
            "the suspended Digimon was bounced"
        );
        assert!(
            c.players[1].hand.iter().any(|x| x == "T-SUS"),
            "it returned to the opponent's hand"
        );
    }

    // Box coverage: effect[1] `[When Digivolving]` — the same bounce body on the other
    // trigger.
    #[test]
    fn when_digivolving_returns_a_suspended_opponent_digimon() {
        static G5: CardDef = CardDef {
            number: "T-G5",
            name: "Green5mon",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(7),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SUSP, &UNSUSP, &G5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 12; // digivolve cost 4 → 8
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-G5"], false));
        g.players[0].hand = vec!["ST18-13".into()];
        g.players[0].deck = vec!["T-G5".into(); 2]; // §8-1-3 digivolve draw
        g.players[1].battle = vec![inst(2, &["T-SUS"], true), inst(3, &["T-UNS"], false)];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Iids(vec![2])], // only the SUSPENDED opponent Digimon is a target
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 2),
            "the suspended Digimon was bounced"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 3),
            "the unsuspended one stayed"
        );
        assert!(
            c.players[1].hand.iter().any(|x| x == "T-SUS"),
            "it returned to the opponent's hand"
        );
    }
}
