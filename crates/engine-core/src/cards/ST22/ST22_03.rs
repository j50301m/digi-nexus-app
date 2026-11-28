//! ST22-03 Kyubimon（キュウビモン） — Yellow Digimon, Lv.4, DP 6000, play cost 5, Champion,
//! [Mysterious Beast], Data, rarity C.
//! Digivolve: Yellow Lv.3: Cost 2 (the DB's plain printed line).
//! Effect: [When Moving] [When Digivolving] Reveal the top 3 cards of your deck. Add 1 card
//!         with [Renamon], [Kyubimon], [Taomon], [Sakuyamon] or [Rika Nonaka] in its name or
//!         the [Onmyōjutsu] or [Plug-In] trait among them to the hand. Return the rest to
//!         the bottom of the deck.
//! Inherited: ＜Barrier＞ (When this Digimon would be deleted in battle, by trashing your top
//!            security card, it isn't deleted.)
//! Security: (none)
//! JA effect: 【移動時】【進化時】自分のデッキの上から3枚オープンする。その中の名称に「レナモン」/
//!            「キュウビモン」/「タオモン」/「サクヤモン」/「牧野留姫」を含むか特徴に「陰陽術」/
//!            「プラグイン」を持つカード1枚を手札に加える。残りはデッキの下に戻す。

use crate::card_query::catalog::st22_03 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st22_03::ADD_PICK;

/// The add filter: any card type, name-contains one of the 5 names OR an
/// [Onmyōjutsu]/[Plug-In] trait.
fn wanted(r: &RevealedCard) -> bool {
    [
        &crate::card_query::catalog::st22_03::NAME_CONTAINS_1,
        &crate::card_query::catalog::st22_03::NAME_CONTAINS_2,
        &crate::card_query::catalog::st22_03::NAME_CONTAINS_3,
        &crate::card_query::catalog::st22_03::NAME_CONTAINS_4,
        &crate::card_query::catalog::st22_03::NAME_CONTAINS_5,
    ]
    .iter()
    .any(|n| r.matches_name(n))
        || r.matches_trait(&query::TRAIT_EXACT_1)
        || r.matches_trait(&query::TRAIT_EXACT_2)
}

// [When Moving] [When Digivolving] Reveal 3; add 1 matching card to the hand; rest to the
// deck bottom.
fn reveal_add_one_rest_bottom(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let revealed = ctx.revealed(&batch);
            if revealed.is_empty() {
                return Ok(Outcome::Nothing);
            }
            // Mandatory add when any candidate matches; none ⇒ all revealed cards go to the bottom.
            let chosen = pick_one_revealed_where(ctx, &revealed, wanted, &ADD_PICK)?;
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(chosen.into_iter().collect())],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "ST22-03",
    name: "キュウビモン",
    card_type: CardType::Digimon,
    form: Form::Champion,
    colors: &[Color::Yellow],
    attribute: Attribute::Data,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(5),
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
    traits: &[crate::TypeTrait::MYSTERIOUS_BEAST],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0, 1],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Moving] [When Digivolving]",
            "【移動時】【進化時】",
            "【移動時】【進化時】",
            "【移动时】【进化时】",
        )),
        text: PromptText::new(
            "[When Moving] [When Digivolving] Reveal the top 3 cards of your deck. Add 1 card with [Renamon], [Kyubimon], [Taomon], [Sakuyamon] or [Rika Nonaka] in its name or the [Onmyōjutsu] or [Plug-In] trait among them to the hand. Return the rest to the bottom of the deck.",
            "【移動時】【進化時】自分のデッキの上から3枚オープンする。その中の名称に「レナモン」/「キュウビモン」/「タオモン」/「サクヤモン」/「牧野留姫」を含むか特徴に「陰陽術」/「プラグイン」を持つカード1枚を手札に加える。残りはデッキの下に戻す。",
            "【移動時】【進化時】從我方卡組最上面翻開3張卡片。將其中1張名稱包含「妖狐獸」/「九尾狐獸」/「祭師獸」/「沙古牙獸」/「牧野留姬」或擁有「陰陽術」/「外掛程式」特徵的卡片加入手牌。其餘卡片放回卡組下面。",
            "【移动时】【进化时】翻开我方卡组最上方的3张卡牌。将其中1张名称中包含“狐狸兽”/“九尾兽”/“道士兽”/“咲耶兽”/“牧野留姫”或拥有“阴阳术”/“插件”特征的卡牌加入手牌。剩余的卡牌放回到卡组最下方。",
        ),
    }],
    effects: &[
        Effect::new(
            When::WhenMoving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| reveal_add_one_rest_bottom(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| reveal_add_one_rest_bottom(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Barrier)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // The yellow Lv.3 digivolve source.
    static Y3: CardDef = CardDef {
        number: "T-Y3",
        name: "Y3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A [Renamon]-NAMED Digimon — a name candidate.
    static RENX: CardDef = CardDef {
        number: "T-RENX",
        name: "レナモン Kid",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A [Rika Nonaka]-NAMED Tamer — "1 card" spans card types.
    static RIKA: CardDef = CardDef {
        number: "T-RIKA",
        name: "牧野留姫",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // A [Plug-In] Option — a trait candidate.
    static PLUG_OPT: CardDef = CardDef {
        number: "T-POPT",
        name: "Plug Option",
        card_type: CardType::Option,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(1),
        traits: &[crate::TypeTrait::PLUG_IN],
        ..CardDef::EMPTY
    };
    // A vanilla Digimon — neither name nor trait: never offered.
    static VAN: CardDef = CardDef {
        number: "T-VAN",
        name: "Vanillamon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static UP5: CardDef = CardDef {
        number: "T-UP5",
        name: "Up5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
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

    fn registry() -> Registry {
        Registry::new(vec![
            &CARD, &Y3, &RENX, &RIKA, &PLUG_OPT, &VAN, &UP5, &FILLER,
        ])
    }

    // [When Digivolving]: the §8-1-3 draw takes the deck top FIRST, then the reveal sees the
    // next 3. Only the name/trait matches are offered (the vanilla is not); the rest return
    // to the deck bottom preserving the revealed top→bottom order.
    #[test]
    fn when_digivolving_reveals_and_adds_matching_card() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 10;
        g.players[0].battle.push(inst(1, &["T-Y3"]));
        g.players[0].hand = vec!["ST22-03".into()];
        // bottom → top: the §8-1-3 draw takes T-FILL; the reveal then sees
        // T-RENX (offset 0), T-RIKA (offset 1), T-VAN (offset 2).
        g.players[0].deck = vec![
            "T-VAN".into(),
            "T-RIKA".into(),
            "T-RENX".into(),
            "T-FILL".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let r = act_with_reveal_order(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
        );
        assert_eq!(r, StepResult::AwaitDecision);
        assert_eq!(
            e.decision().and_then(|d| d.prompt.label.clone()),
            Some(ADD_PICK.text().clone())
        );
        match e.decision().expect("pick").kind.selection_kind() {
            DecisionKind::ChooseCards { options, .. } => {
                assert_eq!(
                    options,
                    &vec!["T-RENX".to_string(), "T-RIKA".to_string()],
                    "the named Digimon + the named Tamer; the vanilla is filtered out"
                );
            }
            other => panic!("unexpected {other:?}"),
        }
        assert_eq!(
            resume_with_reveal_order(&mut e, Answer::Indices(vec![0])),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(
            c.players[0].battle[0].stack(),
            vec!["T-Y3", "ST22-03"],
            "digivolved"
        );
        assert_eq!(c.memory, 3, "the printed line cost 2 was paid");
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-FILL".to_string()),
            "§8-1-3 draw"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-RENX".to_string()),
            "added"
        );
        // Rest to the bottom, revealed top→bottom order preserved: T-VAN deepest.
        assert_eq!(
            c.players[0].deck,
            vec!["T-VAN".to_string(), "T-RIKA".to_string()]
        );
    }

    // §4-17-1 / Appendix A: the breeding→battle MOVE fires the same body — here the only
    // candidate is the trait half ([Plug-In] Option), a forced single that still prompts.
    #[test]
    fn when_moving_triggers_the_reveal_too() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Draw;
        g.turn_count = 1;
        g.memory = 5;
        g.next_iid = 10;
        g.players[0].breeding.push(inst(7, &["ST22-03"]));
        // bottom → top: the Draw-phase draw takes T-FILL; the reveal sees
        // T-POPT (offset 0), T-VAN (offset 1), T-VAN (offset 2).
        g.players[0].deck = vec![
            "T-VAN".into(),
            "T-VAN".into(),
            "T-POPT".into(),
            "T-FILL".into(),
        ];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            act_with_reveal_order(&mut e, Action::AdvancePhase),
            StepResult::Idle
        ); // Draw
        assert_eq!(
            act_with_reveal_order(&mut e, Action::AdvancePhase),
            StepResult::AwaitDecision
        ); // breeding mode
        assert_eq!(
            resume_with_reveal_order(&mut e, Answer::Number(1)),
            StepResult::AwaitDecision
        ); // "move"
        match e.decision().expect("pick").kind.selection_kind() {
            DecisionKind::ChooseCards { options, .. } => {
                assert_eq!(
                    options,
                    &vec!["T-POPT".to_string()],
                    "the trait half matches"
                );
            }
            other => panic!("unexpected {other:?}"),
        }
        assert_eq!(
            resume_with_reveal_order(&mut e, Answer::Indices(vec![0])),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 7),
            "moved to battle"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-POPT".to_string()),
            "added"
        );
        assert_eq!(c.players[0].deck.len(), 2, "the rest returned to the deck");
    }

    // ＜Barrier＞ is INHERITED-only (ST19-02 idiom).
    #[test]
    fn barrier_is_inherited_only() {
        let reg = registry();
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["ST22-03", "T-UP5"]));
        g.players[0].battle.push(inst(2, &["ST22-03"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Barrier));
        assert!(!crate::has_keyword(&g, &reg, 2, Property::Barrier));
    }

    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Barrier);
    }
}
