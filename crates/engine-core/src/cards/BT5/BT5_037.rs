//! BT5-037 Gladimon（グラディモン） — Yellow Digimon, Lv.4, DP 4000, play cost 4, Champion, [Warrior], Vaccine.
//! Digivolve: Yellow Lv.3: Cost 2.
//! Effect: [On Play] You may search your security stack for 1 Digimon card with [Warrior] or [Holy
//!         Warrior] in its type, reveal it, and add it to your hand. If you do, trigger ＜Recovery +1
//!         (Deck)＞. (Place the top card of your deck on top of your security stack.) Then, shuffle
//!         your security stack.
//! Inherited: (none)
//! Security: (none)
//!
//! Q&A:
//!   Q1320 — "It means you can look at all of the cards in your security stack, without revealing
//!     them to your opponent." The look is MANDATORY and precedes the choice.
//!   Q1321 — with nothing addable, "＜Security +1 (Deck)＞ doesn't occur. Shuffle your security
//!     stack, and the effect ends."
//!
//! [On Play]: the look at the whole security stack is mandatory (Q1320) and the add is the optional
//! part (`Op::SearchSecurityToHand`, restricted to Digimon cards — 「デジモンカード」). ＜Recovery +1
//! (Deck)＞ is gated on a card having ACTUALLY been added; the shuffle is unconditional (Q1321).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt5_037::SEARCH_PROMPT;

fn on_play(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::then_sequence(
        vec![Op::SearchSecurityToHand {
            player: p,
            any_traits: vec!["戦士型".to_string(), "聖騎士型".to_string()],
            card_type: Some(CardType::Digimon),
            prompt: SEARCH_PROMPT.clone(),
        }],
        |ctx, applied| {
            let p = ctx.controller;
            let mut ops = Vec::new();
            if applied.took_effect(0) {
                ops.push(Op::ToSecurityFromDeck { player: p, n: 1 }); // ＜Recovery +1 (Deck)＞
            }
            ops.push(Op::ShuffleSecurity { player: p });
            Ok(Outcome::Sequence(ops))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT5-037",
    name: "グラディモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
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
    traits: &[crate::TypeTrait::WARRIOR],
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
            "[On Play] You may search your security stack for 1 Digimon card with [Warrior] or [Holy Warrior] in its type, reveal it, and add it to your hand. If you do, trigger ＜Recovery +1 (Deck)＞. (Place the top card of your deck on top of your security stack.) Then, shuffle your security stack.",
            "【登場時】自分のセキュリティの内容を全て確認して、その中の特徴に「戦士型」か「聖騎士型」を持つデジモンカード1枚をオープンして手札に加えられる。加えたとき、≪リカバリー+1《デッキ》≫（自分はデッキの上からカードを1枚セキュリティの上に置く）。その後、自分のセキュリティをシャッフルする。",
            "【登場時】確認我方安全區卡片全部的內容後，翻開其中1張擁有「戰士型」或「聖騎士型」特徵的數碼寶貝卡，將其加入手牌。加入時，《復活+1《卡組》》（從我方卡組最上面取1張卡片放在安全區上）。之後，將我方的安全區卡片洗牌。",
            "【登场时】确认我方所有的安防卡牌内容，可以翻开其中1张拥有“战士型”或“圣骑士型”特征的数码宝贝卡牌并加入手牌。当加入手牌时，《恢复+1《卡组》》（将我方卡组最上方的1张卡牌置于安防区最上方）。此后，将我方的安防卡牌进行洗牌。",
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

    static WAR: CardDef = CardDef {
        number: "T-WAR",
        name: "Warmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::WARRIOR],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static DECKCARD: CardDef = CardDef {
        number: "T-DK",
        name: "Deckmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    // [On Play]: opt in, add the [Warrior] from security to hand, ＜Recovery +1＞, then shuffle.
    #[test]
    fn searches_adds_warrior_and_recovers() {
        let reg = Registry::new(vec![&CARD, &WAR, &PLAIN, &DECKCARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 4;
        g.next_iid = 10;
        g.players[0].hand = vec!["BT5-037".into()];
        g.players[0].security = vec!["T-PLN".into(), "T-WAR".into()]; // 1 Warrior + 1 plain
        g.players[0].deck = vec!["T-DK".into(); 3];
        g.players[1].deck = vec!["T-DK".into(); 3];
        let sec_before = g.players[0].security.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseCards { options, .. } => {
                    assert_eq!(options.len(), 1, "only the [Warrior] is a candidate");
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-WAR"),
            "the [Warrior] was added to hand"
        );
        // Removed 1 (added to hand) + added 1 (Recovery) ⇒ net same count.
        assert_eq!(
            c.players[0].security.len(),
            sec_before,
            "−1 search add, +1 Recovery → net unchanged"
        );
    }

    /// The prompt sequence this search shows: a widened or narrowed candidate list
    /// reshapes it, which a reactive "answer index 0" test cannot see.
    #[test]
    fn the_search_offers_only_warrior_digimon() {
        let reg = Registry::new(vec![&CARD, &WAR, &PLAIN, &DECKCARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 4;
        g.next_iid = 10;
        g.players[0].hand = vec!["BT5-037".into()];
        g.players[0].security = vec!["T-PLN".into(), "T-WAR".into()]; // 1 Warrior + 1 plain
        g.players[0].deck = vec!["T-DK".into(); 3];
        g.players[1].deck = vec!["T-DK".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut prompts: Vec<String> = Vec::new();
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            prompts.push(match &kind {
                DecisionKind::YesNo | DecisionKind::Confirm => "YesNo".to_string(),
                DecisionKind::ChooseCards {
                    options, min, max, ..
                } => format!("Cards{options:?} {min}..{max}"),
                DecisionKind::ChooseDigimon {
                    options, min, max, ..
                } => {
                    format!("Digimon{options:?} {min}..{max}")
                }
                DecisionKind::ChooseMode { labels, .. } => format!("Mode({})", labels.len()),
                other => format!("{other:?}"),
            });
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.iter().take(1).copied().collect()))
                }
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(prompts, ["Cards[\"T-WAR\"] 0..1"]);
    }

    /// Q1320: the look at the whole security stack is owed even when nothing in it can be added —
    /// and the question itself must not leak whether a match is in there.
    #[test]
    fn an_all_miss_security_stack_is_still_shown_to_its_owner() {
        let reg = Registry::new(vec![&CARD, &WAR, &PLAIN, &DECKCARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 4;
        g.next_iid = 10;
        g.players[0].hand = vec!["BT5-037".into()];
        g.players[0].security = vec!["T-PLN".into(), "T-PLN".into()]; // no [Warrior] at all
        g.players[0].deck = vec!["T-DK".into(); 3];
        g.players[1].deck = vec!["T-DK".into(); 3];
        let sec_before = g.players[0].security.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut inspected = 0;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let d = e.decision().expect("decision").clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseCards { options, max, .. } => {
                    assert!(options.is_empty() && max == 0, "nothing addable");
                    assert!(
                        d.prompt.inspection.is_some(),
                        "the owner still sees the whole security stack"
                    );
                    inspected += 1;
                    e.answer_choice(Answer::Indices(vec![]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(inspected, 1, "the mandatory look happened exactly once");
        let c = e.committed();
        assert_eq!(
            c.players[0].security.len(),
            sec_before,
            "no Recovery → security size unchanged"
        );
    }

    // Declining the add still shuffles (no Recovery, since nothing was added).
    #[test]
    fn declining_still_shuffles_no_recovery() {
        let reg = Registry::new(vec![&CARD, &WAR, &DECKCARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 4;
        g.next_iid = 10;
        g.players[0].hand = vec!["BT5-037".into()];
        g.players[0].security = vec!["T-WAR".into()];
        g.players[0].deck = vec!["T-DK".into(); 3];
        g.players[1].deck = vec!["T-DK".into(); 3];
        let sec_before = g.players[0].security.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![])), // decline the add
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-WAR"),
            "nothing added"
        );
        assert_eq!(
            c.players[0].security.len(),
            sec_before,
            "no Recovery → security size unchanged"
        );
    }
}
