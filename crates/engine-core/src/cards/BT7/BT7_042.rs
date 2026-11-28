//! BT7-042 AncientKazemon（エンシェントイリスモン） — Yellow Digimon, Lv.6, DP 13000, play cost 13, Mega,
//! [Ancient Birdkin]/[Ten Warriors], Vaccine.
//! Digivolve: Yellow Lv.5: Cost 5.
//! Effect: [Opponent's Turn] While a card with [Hybrid] in its traits is in this Digimon's
//!         digivolution cards, all of your Security Digimon get +4000 DP.
//!         [On Deletion] You may play 1 yellow level 4 or lower card with [Hybrid] in its traits
//!         from your hand without paying its memory cost.
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt7_042::PLAY_GATE;

/// "a card with [Hybrid] in its traits" among a stack's digivolution cards (below the top).
fn hybrid_trait_in_digivolution_cards<'g, B: BoardRead<'g>>(
    game: B,
    registry: impl RegistryRead<'g>,
    self_iid: impl std::borrow::Borrow<<B::Identities as IdentityFamily>::Instance>,
) -> bool {
    let registry = registry.read_registry();

    let Some(inst) = game.instance(self_iid) else {
        return false;
    };
    inst.under_cards(registry)
        .any(|(_, d)| crate::card_query::catalog::bt7_042::TRAIT_EXACT_1.matches(&d))
}

/// box 1: +4000 to your Security Digimon while a [Hybrid]-trait digivolution card is present.
fn security_plus_4000_if_hybrid(pctx: &PersistentCtx) -> i32 {
    if pctx
        .self_iid
        .clone()
        .as_ref()
        .is_some_and(|iid| hybrid_trait_in_digivolution_cards(pctx.game, pctx.registry, iid))
    {
        4000
    } else {
        0
    }
}

/// box 2 play filter: a yellow Lv.4-or-lower card with the [Hybrid] trait.
fn yellow_le4_hybrid_trait(d: LiveCard<'_>) -> bool {
    d.printed_colors().contains(&Color::Yellow)
        && d.is_level_at_most(4)
        && crate::card_query::catalog::bt7_042::TRAIT_EXACT_1.matches(&d)
}

pub static CARD: CardDef = CardDef {
    number: "BT7-042",
    name: "エンシェントイリスモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(13),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(5),
        cost: 5,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[
        crate::TypeTrait::ANCIENT_BIRDKIN,
        crate::TypeTrait::TEN_WARRIORS,
    ],
    security_mods: &[SecurityMod {
        active_at: ActiveAt::Top,
        turn: TurnScope::OpponentTurn,
        side: SecuritySide::Yours,
        apply: security_plus_4000_if_hybrid,
    }],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Deletion]",
            "【消滅時】",
            "【消滅時】",
            "【消灭时】",
        )),
        text: PromptText::new(
            "[On Deletion] You may play 1 yellow level 4 or lower card with [Hybrid] in its traits from your hand without paying its memory cost.",
            "【消滅時】自分の手札から、特徴に「ハイブリッド体」を持つ黄のLv.4以下のカード1枚をコストを支払わずに登場できる。",
            "【消滅時】從我方手牌中，1張擁有「混合體」特徵的黃色Lv.4以下卡片不需耗費消耗值即可登場。",
            "【消灭时】可以从我方的手牌中，不支付费用登场1张拥有“混合体”特征的等级不高于Lv.4的黄色卡牌。",
        ),
    }],
    effects: &[Effect::new(
        When::OnDeletion,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                play_one_card_from_zones_gated(
                    ctx,
                    &[Zone::Hand],
                    yellow_le4_hybrid_trait,
                    &PLAY_GATE,
                )
            },
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Hybrid]-trait Lv.5 digivolution card.
    static HYBRID5: CardDef = CardDef {
        number: "T-HYB5",
        name: "ジェットシルフィーモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[],
        form: Form::Hybrid,
        ..CardDef::EMPTY
    };
    // A plain Lv.5 digivolution card (no [Hybrid] trait).
    static PLAIN5: CardDef = CardDef {
        number: "T-P5",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static CHECKER: CardDef = CardDef {
        number: "T-CHK",
        name: "Checkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(9000), // beats a bare 6000 SD; loses to 6000+4000 = 10000
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static SECD: CardDef = CardDef {
        number: "T-SECD",
        name: "Secdmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A yellow Lv.4 [Hybrid]-trait card in hand for the [On Deletion] play.
    static HAND_HYB: CardDef = CardDef {
        number: "T-HHYB",
        name: "フェアリモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        form: Form::Hybrid,
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[],
        ..CardDef::EMPTY
    };
    static KILLER: CardDef = CardDef {
        number: "T-KILL",
        name: "Killmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(7),
        dp: CardNumber::new(20000),
        play_cost: CardNumber::new(15),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // box 1: on the opponent's turn, with a [Hybrid]-trait under-card, the revealed 6000 SD reads
    // 10000 (+4000) and deletes the 9000 checker.
    #[test]
    fn security_digimon_plus_4000_with_hybrid_under_card() {
        let reg = Registry::new(vec![&CARD, &HYBRID5, &CHECKER, &SECD]);
        let mut g = Game::new();
        g.turn = 1; // opponent's (p1's) turn
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.players[0]
            .battle
            .push(inst(1, &["T-HYB5", "BT7-042"], false)); // [Hybrid] under-card
        g.players[0].security = vec!["T-SECD".into()];
        g.players[1].battle.push(inst(20, &["T-CHK"], false));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 20,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle
        );
        assert_eq!(
            e.committed().players[1].battle.len(),
            0,
            "checker deleted by 10000 SD"
        );
    }

    // box 1 condition: a PLAIN under-card (no [Hybrid] trait) → no buff (the 6000 SD loses to 9000).
    #[test]
    fn no_buff_without_hybrid_under_card() {
        let reg = Registry::new(vec![&CARD, &PLAIN5, &CHECKER, &SECD]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.players[0]
            .battle
            .push(inst(1, &["T-P5", "BT7-042"], false));
        g.players[0].security = vec!["T-SECD".into()];
        g.players[1].battle.push(inst(20, &["T-CHK"], false));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 20,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle
        );
        assert_eq!(
            e.committed().players[1].battle.len(),
            1,
            "checker survives — no buff"
        );
    }

    // box 2 [On Deletion]: opt in, play a yellow Lv.4 [Hybrid]-trait card from hand for free.
    #[test]
    fn on_deletion_plays_hybrid_from_hand() {
        let reg = Registry::new(vec![&CARD, &PLAIN5, &HAND_HYB, &KILLER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's (p1's) turn — they attack
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -3; // 3 on p1's side
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(inst(1, &["T-P5", "BT7-042"], true)); // suspended → attackable
        g.players[0].hand = vec!["T-HHYB".into()];
        g.players[1].battle.push(inst(20, &["T-KILL"], false));
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Attack {
            attacker: 20,
            target: crate::AttackTargetData::Digimon(1),
        });
        assert_eq!(r, StepResult::AwaitDecision);
        let r = e.answer_choice(Answer::Indices(vec![0])); // opt in
        let r = if r == StepResult::AwaitDecision {
            e.answer_choice(Answer::Indices(vec![0])) // the sole hand Hybrid (forced)
        } else {
            r
        };
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-HHYB")),
            "the yellow Lv.4 [Hybrid] was played for free"
        );
    }
}
