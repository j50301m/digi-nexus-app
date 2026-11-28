//! BT12-068 MetalGreymon（メタルグレイモン） — Digimon / Black,Red / Lv.5 / DP 7000 / play 7
//! digivolve: Black Lv.4: cost 4 · [Special Digivolution Condition] [Digivolve] 3 from Lv.4 w/[Greymon] in name
//! Form: Ultimate · Attribute: Vaccine · Traits: [Cyborg]
//! [Effect] ＜Raid＞ (When this Digimon attacks, you may switch the target of attack to 1 of your
//!          opponent's unsuspended Digimon with the highest DP.)
//!          [All Turns][Once Per Turn] When an attack target is switched, you may play 1 black or red
//!          Tamer card with a play cost of 4 or less from your hand without paying the cost.
//! [Inherited] [Your Turn] While this Digimon has [Greymon] or [Omnimon] in its name, it gains ＜Piercing＞.
//! [Security] (none)
//! Q&A: Q2207 a ＜Blocker＞ block counts as a target switch; Q2208 the [All Turns] box fires even when
//!      the switched attack was made by another of your Digimon or an opponent's Digimon (any switch).

use crate::card_query::catalog::bt12_068 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt12_068::PLAY_TAMER_GATE;

/// "1 black or red Tamer card with a play cost of 4 or less" — the [All Turns] play target.
fn black_or_red_tamer_le4(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Tamer
        && (d.printed_colors().contains(&Color::Black) || d.printed_colors().contains(&Color::Red))
        && d.is_play_cost_at_most(4)
}

fn on_target_switched(ctx: &ActivationCtx) -> RunResult {
    // Q2208: fires on ANY attack-target switch (made by your other Digimon or the opponent), so the
    // event is not gated to a friendly attacker — only the [Once Per Turn] limits it.
    let Event::TargetSwitched { .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    play_one_card_from_zones_gated(ctx, &[Zone::Hand], black_or_red_tamer_le4, &PLAY_TAMER_GATE)
}

fn inherited_piercing_condition(pctx: &PersistentCtx) -> bool {
    // "While this Digimon has [Greymon] or [Omnimon] in its name" — the carrier's TOP card name.
    pctx.this_card()
        .is_some_and(|d| d.matches_name(&query::PRINTED_1) || d.matches_name(&query::PRINTED_2))
}

pub static CARD: CardDef = CardDef {
    number: "BT12-068",
    name: "メタルグレイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] 3 from Lv.4 w/[Greymon] in name — name-CONTAINS.
        DigivolveReq {
            level: Some(4),
            cost: 3,
            name: Some("グレイモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::CYBORG],
    properties: &[Property::Raid],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[All Turns][Once Per Turn]",
            "【お互いのターン】[ターンに1回]",
            "【雙方回合】［每回合1次］",
            "【双方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[All Turns][Once Per Turn] When an attack target is switched, you may play 1 black or red Tamer card with a play cost of 4 or less from your hand without paying the cost.",
            "【お互いのターン】[ターンに1回]アタックの対象が変更されたとき、自分の手札から、黒か赤の登場コスト4以下のテイマーカード1枚をコストを支払わずに登場できる。",
            "【雙方回合】［每回合1次］攻擊對象變更時，從我方手牌中，1張黑色或紅色登場消耗值4以下的馴獸師卡不需耗費消耗值即可登場。",
            "【双方的回合】[每回合1次]当攻击对象被变更时，可以从我方的手牌中，不支付费用登场1张登场费用不高于4的黑色或红色驯兽师卡牌。",
        ),
    }],
    effects: &[Effect::new(
        When::TargetSwitched,
        EffectBox {
            turn: TurnScope::Always,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| on_target_switched(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: inherited_piercing_condition,
            grants: &[Modifier::Keyword(Property::Piercing)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static RED_TAMER4: CardDef = CardDef {
        number: "T-RT4",
        name: "RedTamer4",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FRIEND_ATK: CardDef = CardDef {
        number: "T-FA",
        name: "FriendAtk",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static BLOCKER: CardDef = CardDef {
        number: "T-BLK",
        name: "Blkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(4),
        properties: &[Property::Blocker],
        ..CardDef::EMPTY
    };
    static GREYMON_TOP: CardDef = CardDef {
        number: "T-GM",
        name: "グレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static PLAIN_TOP: CardDef = CardDef {
        number: "T-PT",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    #[test]
    fn special_digivolve_line_present() {
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name == Some("グレイモン") && r.level == Some(4) && r.cost == 3)
        );
        assert!(CARD.properties.contains(&Property::Raid));
    }

    // Inherited ＜Piercing＞ only while a [Greymon]/[Omnimon]-named top, and only on your turn.
    #[test]
    fn inherited_piercing_name_gated() {
        let reg = Registry::new(vec![&CARD, &GREYMON_TOP, &PLAIN_TOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.players[0]
            .battle
            .push(inst(1, &["BT12-068", "T-GM"], false)); // Greymon top
        g.players[0]
            .battle
            .push(inst(2, &["BT12-068", "T-PT"], false)); // plain top
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::Piercing,
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Piercing),
            "Greymon top → ＜Piercing＞"
        );
        assert!(
            !crate::has_keyword(&g, &reg, 2, Property::Piercing),
            "plain top → none"
        );
    }

    // [All Turns][OPT]: when an attack target is switched (a block), play a black/red Tamer ≤4 free.
    #[test]
    fn target_switch_plays_tamer_free() {
        let reg = Registry::new(vec![&CARD, &RED_TAMER4, &FRIEND_ATK, &BLOCKER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 0;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT12-068"], false)); // MetalGreymon (the reactor)
        g.players[0].battle.push(inst(2, &["T-FA"], false)); // a friendly attacker, will be blocked
        g.players[0].hand = vec!["T-RT4".into()]; // a red Tamer ≤4
        g.players[1].battle.push(inst(10, &["T-BLK"], false)); // ＜Blocker＞
        let mut e = Engine::new(g, &reg);
        let _ = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        let mut r = e.answer_choice(Answer::Iids(vec![10])); // declare the block → target switch
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-RT4")),
            "the red Tamer was played from hand by the target-switch effect"
        );
    }
}
