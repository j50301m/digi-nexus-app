//! EX7-057 Loudmon（ラウドモン） — digimon / purple·red / Lv.5 / DP 7000 / play 7 / Ultimate / Virus / [Cyborg]·[LIBERATOR].
//! Digivolve: colors purple·red; cost 4; level 4.
//! Effect: [特殊進化] 〔進化〕特徴に「魔竜型」/「邪竜型」を持つLv.4:コスト3
//! 【登場時】【進化時】自分の手札2枚を破棄する。その後、DP7000以下の相手のデジモン1体を消滅させる。〈ルール〉特徴:タイプ「魔竜型」を持つ。
//! Inherited: 【自分のターン】自分の手札が4枚以下の間、特徴に「魔竜型」/「邪竜型」を持つ自分のデジモン全ては≪Sアタック+1≫を得る。
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex7_057::DELETE_PICK;
use crate::decision::prompt::catalog::ex7_057::TRASH_TWO_PICK;

/// A Digimon with the [Dark Dragon] or [Evil Dragon] trait (the inherited SecA recipient).
fn dark_or_evil_dragon(d: &FieldCard<'_>) -> bool {
    crate::card_query::catalog::ex7_057::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::ex7_057::TRAIT_EXACT_2.matches(&d)
}

/// The independent second sentence of Loudmon's effect.
fn delete_small_opponent(ctx: &Ctx) -> RunResult {
    if let Some(t) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon()
            .max_dp(CardNumber::new(7000_i32).plus(ctx.dp_deletion_cap_bonus())),
        false,
        &DELETE_PICK,
    )? {
        return Ok(Outcome::Sequence(vec![Op::Delete { iid: t }]));
    }
    Ok(Outcome::Nothing)
}

/// `[On Play]`/`[When Digivolving]`: trash as many hand cards as possible, up to 2, then delete an
/// opponent Digimon with ≤7000 DP.
fn on_play(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let want = ctx.game.own_hand().len().min(2) as u8;
    if want == 0 {
        return delete_small_opponent(ctx);
    }
    let indices = ctx.pick_zone_cards_for_prompt(
        p,
        p,
        CardZone::Hand,
        CardFilter::any(),
        want,
        want,
        &TRASH_TWO_PICK,
    )?;
    if indices.is_empty() {
        return delete_small_opponent(ctx);
    }
    Ok(Outcome::then_sequence(
        vec![Op::TrashFromHand { player: p, indices }],
        |ctx, _| delete_small_opponent(ctx),
    ))
}

pub static CARD: CardDef = CardDef {
    number: "EX7-057",
    name: "ラウドモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Red],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.4 w/[Dark Dragon]/[Evil Dragon] trait: Cost 3 — "/" OR
        // → two trait lines (colour-agnostic).
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["魔竜型"],
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["邪竜型"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::CYBORG, crate::TypeTrait::LIBERATOR],
    rule_traits: &["魔竜型"],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0, 1],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play] [When Digivolving]",
            "【登場時】【進化時】",
            "【登場時】【進化時】",
            "【登场时】【进化时】",
        )),
        text: PromptText::new(
            "[On Play] [When Digivolving] Trash 2 cards in your hand. Then, delete 1 of your opponent's Digimon with 7000 DP or less.",
            "【登場時】【進化時】自分の手札2枚を破棄する。その後、DP7000以下の相手のデジモン1体を消滅させる。",
            "【登場時】【進化時】廢除我方手牌2張。之後，消滅對方1隻DP值7000以下的數碼寶貝。",
            "【登场时】【进化时】丢弃我方的2张手牌。此后，消灭对方1只DP不高于7000的数码宝贝。",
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
                run: |ctx| on_play(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        // [Inherited][Your Turn] While your hand ≤4, all your [Dark Dragon]/[Evil Dragon] Digimon
        // gain ＜Security A. +1＞.
        active_at: ActiveAt::Inherited,
        scope: Scope::YourMatching(dark_or_evil_dragon),
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |pctx| pctx.game.hand_len(pctx.controller) <= 4,
            grants: &[Modifier::Keyword(Property::SecurityAttack(1))],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static FODDER: CardDef = CardDef {
        number: "T-FOD",
        name: "Foddermon",
        card_type: CardType::Option,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };
    // A ≤7000 DP opponent Digimon (the delete target).
    static SMALL: CardDef = CardDef {
        number: "T-SM",
        name: "Smallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // An >7000 DP opponent Digimon (never a target).
    static BIG: CardDef = CardDef {
        number: "T-BG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    // A [Dark Dragon] Digimon of yours (the SecA recipient).
    static DD: CardDef = CardDef {
        number: "T-DD",
        name: "DarkDragonmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::DARK_DRAGON],
        ..CardDef::EMPTY
    };
    // A non-dragon Digimon of yours (control: never gains SecA).
    static PLAIN: CardDef = CardDef {
        number: "T-PL",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A plain purple Lv.4 source with NO [Dark Dragon]/[Evil Dragon] trait — matches ONLY the
    // printed purple line (cost 4), so digivolving onto it never raises a line-choice ChooseMode.
    static PURPLE4: CardDef = CardDef {
        number: "T-PU4",
        name: "Purple4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 60;
        g
    }

    // [On Play] via a real PlayFromHand: trash 2 hand cards, then delete the ≤7000 DP opponent.
    #[test]
    fn on_play_trashes_two_then_deletes_small() {
        let reg = Registry::new(vec![&CARD, &FODDER, &SMALL, &BIG]);
        let mut g = base_game();
        g.memory = 10; // above the play cost of 7
        g.players[0].hand = vec!["EX7-057".into(), "T-FOD".into(), "T-FOD".into()];
        g.players[1].battle.push(inst(20, &["T-SM"]));
        g.players[1].battle.push(inst(21, &["T-BG"]));
        let mut e = Engine::new(g, &reg);
        let action = Action::PlayFromHand { player: 0, idx: 0 };
        assert!(
            legal_actions(e.committed(), e.registry())
                .expect("board query settles")
                .contains(&action)
        );
        let mut r = e.act(action);
        assert_eq!(r, StepResult::AwaitDecision);
        assert_eq!(
            e.decision().expect("trash pick").prompt.label.as_ref(),
            Some(TRASH_TWO_PICK.text())
        );
        r = e.answer_choice(Answer::Indices(vec![0, 1]));
        assert_eq!(r, StepResult::AwaitDecision);
        assert_eq!(
            e.game().players[0].hand.len(),
            0,
            "trash completed before delete pick"
        );
        assert_eq!(
            e.game().players[0].trash.len(),
            2,
            "both chosen cards are already trashed"
        );
        let options = match e
            .decision()
            .expect("delete pick")
            .kind
            .selection_kind()
            .clone()
        {
            DecisionKind::ChooseDigimon { options, .. } => options,
            other => panic!("expected delete pick, got {other:?}"),
        };
        assert_eq!(
            options,
            vec![20],
            "only the ≤7000 DP Digimon is a fresh candidate"
        );
        r = e.answer_choice(Answer::Iids(vec![20]));
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(c.players[0].hand.is_empty(), "both fodder trashed");
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "the ≤7000 Digimon was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 21),
            "the >7000 Digimon is safe"
        );
    }

    #[test]
    fn on_play_with_empty_hand_still_deletes() {
        let reg = Registry::new(vec![&CARD, &SMALL]);
        let mut g = base_game();
        g.memory = 10;
        g.players[0].hand = vec!["EX7-057".into()];
        g.players[1].battle.push(inst(20, &["T-SM"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Iids(vec![20])],
        );
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 20),
            "the delete remains mandatory when no hand card can be trashed"
        );
    }

    // The digivolution bonus draw supplies the second card to trash.
    #[test]
    fn when_digivolving_trashes_available_then_deletes_small() {
        let reg = Registry::new(vec![&CARD, &FODDER, &SMALL, &BIG, &PURPLE4]);
        let mut g = base_game();
        g.memory = 10; // above the printed purple Lv.4 line's cost of 4
        g.players[0].battle.push(inst(1, &["T-PU4"]));
        g.players[0].hand = vec!["EX7-057".into(), "T-FOD".into()];
        g.players[0].deck = vec!["T-FOD".into()]; // §8-1-3 bonus draw
        g.players[1].battle.push(inst(20, &["T-SM"]));
        g.players[1].battle.push(inst(21, &["T-BG"]));
        let mut e = Engine::new(g, &reg);
        let action = Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        };
        assert!(
            legal_actions(e.committed(), e.registry())
                .expect("board query settles")
                .contains(&action)
        );
        let mut r = e.act(action);
        assert_eq!(r, StepResult::AwaitDecision);
        assert_eq!(
            e.decision().expect("trash pick").prompt.label.as_ref(),
            Some(TRASH_TWO_PICK.text())
        );
        r = e.answer_choice(Answer::Indices(vec![0, 1]));
        assert_eq!(r, StepResult::AwaitDecision);
        assert_eq!(
            e.game().players[0].hand.len(),
            0,
            "trash completed before delete pick"
        );
        assert_eq!(
            e.game().players[0].trash.len(),
            2,
            "both chosen cards are already trashed"
        );
        let options = match e
            .decision()
            .expect("delete pick")
            .kind
            .selection_kind()
            .clone()
        {
            DecisionKind::ChooseDigimon { options, .. } => options,
            other => panic!("expected delete pick, got {other:?}"),
        };
        assert_eq!(
            options,
            vec![20],
            "only the ≤7000 DP Digimon is a fresh candidate"
        );
        r = e.answer_choice(Answer::Iids(vec![20]));
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(c.players[0].hand.is_empty(), "both hand cards trashed");
        assert_eq!(
            c.players[0].battle[0].stack_top().map(String::as_str),
            Some("EX7-057"),
            "digivolved"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "the ≤7000 Digimon was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 21),
            "the >7000 Digimon is safe"
        );
    }

    // REVERT-PROOF inherited aura: on your turn with hand ≤4, your [Dark Dragon] Digimon gains
    // ＜Security A. +1＞; a non-dragon does NOT; with hand >4 the aura is off.
    #[test]
    fn inherited_secattack_gated_on_hand_and_trait() {
        let reg = Registry::new(vec![&CARD, &DD, &PLAIN, &FODDER]);
        let mut g = base_game();
        // Loudmon buried under a Lv.4 top so its INHERITED box is live; both a [Dark Dragon] and a
        // plain Digimon of yours on board.
        g.players[0].battle.push(inst(1, &["EX7-057", "T-DD"])); // carrier's top is [Dark Dragon]
        g.players[0].battle.push(inst(2, &["T-PL"])); // a plain Digimon
        g.players[0].hand = vec!["T-FOD".into()]; // hand = 1 (≤4)
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::SecurityAttack(1),
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(1)),
            "the [Dark Dragon] carrier gains ＜Security A. +1＞ with hand ≤4"
        );
        assert!(
            !crate::has_keyword(&g, &reg, 2, Property::SecurityAttack(1)),
            "a non-dragon Digimon does NOT gain ＜Security A. +1＞"
        );
        // Hand > 4 → the aura is off.
        g.players[0].hand = vec!["T-FOD".into(); 5];
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(1)),
            "with hand > 4 the aura is off"
        );
        // On the opponent's turn ([Your Turn] gate) → off even with a small hand.
        g.players[0].hand = vec!["T-FOD".into()];
        g.turn = 1;
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(1)),
            "the [Your Turn] aura is off on the opponent's turn"
        );
    }
}
