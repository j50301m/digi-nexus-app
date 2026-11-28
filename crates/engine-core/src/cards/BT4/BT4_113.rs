//! BT4-113 AncientGreymon（エンシェントグレイモン） — Red Digimon, Lv.6, DP 13000, play cost 12.
//! Digivolve: Lv.5 red, cost 5.
//! Form: Mega · Attribute: Vaccine · Type: Ancient Dragon / Ten Warriors.
//! Effect: [Your Turn] For each Digimon card in this Digimon's digivolution cards with [Greymon] in
//!         its name (other than [DoruGreymon], [BurningGreymon], or [DexDoruGreymon]) or [Hybrid] in
//!         its form, this Digimon gains ＜Security Attack +1＞.
//!         [On Deletion] You may play 1 red level 4 or lower Digimon card with [Hybrid] in its form
//!         from your hand without paying its memory cost.
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

/// "a red level 4 or lower Digimon card with [Hybrid] in its form" — the [On Deletion] play filter.
fn red_le4_hybrid(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_colors().contains(&Color::Red)
        && d.is_level_at_most(4)
        && crate::card_query::catalog::bt4_113::TRAIT_EXACT_1.matches(&d)
}

use crate::decision::prompt::catalog::bt4_113::PLAY_GATE;
pub static CARD: CardDef = CardDef {
    number: "BT4-113",
    name: "エンシェントグレイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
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
        crate::TypeTrait::ANCIENT_DRAGON,
        crate::TypeTrait::TEN_WARRIORS,
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Counted {
            count: |pctx| {
                pctx.count_under(pctx.self_iid.as_ref()?, |_, d| {
                    greymon_named(&d, &crate::card_query::catalog::bt4_113::NAME_CONTAINS_1)
                        || crate::card_query::catalog::bt4_113::TRAIT_EXACT_1.matches(&d)
                })
                .nonzero()
            },
            grants: &[CountedModifier::SecurityAttack(1)],
        },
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
            "[On Deletion] You may play 1 red level 4 or lower Digimon card with [Hybrid] in its form from your hand without paying its memory cost.",
            "【消滅時】自分の手札から、特徴に「ハイブリッド体」を持つ赤のLv.4以下のデジモンカード1枚をコストを支払わずに登場できる。",
            "【消滅時】從我方手牌中，1張擁有「混合體」特徵的LV4以下紅色數碼寶貝卡不需耗費消耗值即可登場。",
            "【消灭时】可以从我方的手牌中，不支付费用登场1张拥有“混合体”特征的等级不高于Lv.4的红色数码宝贝卡牌。",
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
                play_one_card_from_zones_gated(ctx, &[Zone::Hand], red_le4_hybrid, &PLAY_GATE)
            },
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Greymon]-named Lv.5 digivolution card (counts).
    static GREYMON: CardDef = CardDef {
        number: "T-GREY",
        name: "グレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A [Hybrid]-form Lv.4 digivolution card (counts).
    static HYBRID: CardDef = CardDef {
        number: "T-HYB",
        name: "アグニモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        form: Form::Hybrid,
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A plain Lv.4 digivolution card (does NOT count).
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // BurningGreymon — a [Greymon] EXCEPTION (does NOT count).
    static BURNING: CardDef = CardDef {
        number: "T-BURN",
        name: "ヴリトラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A red Lv.3 [Hybrid]-form Digimon in hand for the [On Deletion] play.
    static HAND_HYB: CardDef = CardDef {
        number: "T-HHYB",
        name: "フレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        form: Form::Hybrid,
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A big opponent attacker that deletes AncientGreymon in battle (13000 < 20000).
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

    fn stack(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Your Turn]: 2 matching digivolution cards (Greymon + Hybrid) → ＜Security Attack +2＞; the
    // BurningGreymon exception and the plain card don't count.
    #[test]
    fn security_attack_counts_matching_digivolution_cards() {
        let reg = Registry::new(vec![&CARD, &GREYMON, &HYBRID, &PLAIN, &BURNING]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        // Stack bottom→top: GREYMON, HYBRID, PLAIN, BURNING (digivolution cards), AncientGreymon top.
        g.players[0].battle.push(stack(
            1,
            &["T-GREY", "T-HYB", "T-PLAIN", "T-BURN", "BT4-113"],
        ));
        // 2 matching digivolution cards (Greymon + Hybrid) → a single ＜Security Attack +2＞ grant
        // (the engine's `security_check_count` sums it to 1 base + 2 = 3 checks).
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::SecurityAttack(2),
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(2)),
            "+2 from the 2 matching digivolution cards"
        );
        // The exact value is +2, not +1 (ヴリトラモン and the plain card hold no 「グレイモン」).
        assert!(!crate::has_keyword(
            &g,
            &reg,
            1,
            Property::SecurityAttack(4)
        ));
    }

    // On the OPPONENT's turn the [Your Turn] persistent is off.
    #[test]
    fn security_attack_off_on_opponent_turn() {
        let reg = Registry::new(vec![&CARD, &GREYMON]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.players[0].battle.push(stack(1, &["T-GREY", "BT4-113"]));
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(1)),
            "no bonus off your turn"
        );
    }

    // [On Deletion]: opt in, play a red Lv.3 [Hybrid] from hand for free.
    #[test]
    fn on_deletion_plays_hybrid_from_hand() {
        let reg = Registry::new(vec![&CARD, &GREYMON, &HAND_HYB, &KILLER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's (p1's) turn — they attack
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -3; // 3 on p1's side
        g.next_iid = 30;
        // AncientGreymon on the field (suspended so the opponent can attack it); a red Lv.3 Hybrid
        // in p0's hand for the [On Deletion] play.
        g.players[0].battle.push(stack(1, &["T-GREY", "BT4-113"]));
        g.players[0].battle[0].suspended = true;
        g.players[0].hand = vec!["T-HHYB".into()];
        g.players[1].battle.push(stack(20, &["T-KILL"]));
        let mut e = Engine::new(g, &reg);
        // Opponent (p1) attacks the suspended AncientGreymon; it loses (13000 < 20000) and is
        // deleted → its [On Deletion] fires for p0 (the gate yes/no, then the hand pick).
        let r = e.act(Action::Attack {
            attacker: 20,
            target: crate::AttackTargetData::Digimon(1),
        });
        assert_eq!(r, StepResult::AwaitDecision);
        let r = e.answer_choice(Answer::Indices(vec![0])); // opt in
        let r = if r == StepResult::AwaitDecision {
            e.answer_choice(Answer::Indices(vec![0])) // pick the hand Hybrid (forced, single)
        } else {
            r
        };
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| { i.stack_top().map(String::as_str) == Some("T-HHYB") }),
            "the red Lv.3 Hybrid was played for free from hand"
        );
    }
}
