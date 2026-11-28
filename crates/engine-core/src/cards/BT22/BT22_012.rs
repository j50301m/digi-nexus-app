//! BT22-012 RizeGreymon（ライズグレイモン） — Digimon / Red·Black / Lv.5 / DP 8000 / play 8 / Ultimate / Vaccine /
//!   [Cyborg]/[CS].
//! Digivolve: Red/Black Lv.4: Cost 4 (§4-24 two single-colour OR lines, NEVER `colors:&[Red,Black]`).
//! [Special Digivolution Condition] [Digivolve] Lv.4 w/[Greymon] in name or w/[CS] trait: Cost 3.
//! [Effect]
//!   ＜Raid＞
//!   [When Digivolving] If you have 1 or fewer Tamers, from your hand and without paying the cost, you
//!     may play 1 red or black Tamer card with a play cost of 4 or less or 1 Tamer card with the [CS]
//!     trait.
//! [Inherited] ＜Security A. +1＞
//! [Security] (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt22_012::PLAY_GATE;
use crate::decision::prompt::catalog::bt22_012::PLAY_PICK;

/// "1 red or black Tamer card with a play cost of 4 or less OR 1 Tamer card with the [CS] trait".
fn eligible_tamer(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Tamer
        && ((d.is_play_cost_at_most(4)
            && (d.printed_colors().contains(&Color::Red)
                || d.printed_colors().contains(&Color::Black)))
            || crate::card_query::catalog::bt22_012::TRAIT_EXACT_1.matches(&d))
}

/// The controller's number of field Tamers.
fn your_tamer_count(ctx: &Ctx) -> usize {
    ctx.game
        .battle(ctx.controller)
        .filter(|i| top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_tamer()))
        .count()
}

fn when_digivolving_play_tamer(ctx: &ActivationCtx) -> RunResult {
    // "If you have 1 or fewer Tamers".
    if your_tamer_count(ctx) > 1 {
        return Ok(Outcome::Nothing);
    }
    let p = ctx.controller;
    let cands: Vec<usize> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(eligible_tamer))
        .map(|(i, _)| i)
        .collect();
    // "you may" — labeled gate first; no candidate ⇒ skip.
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_GATE, |ctx| {
        let opts: Vec<CardId> = cands
            .iter()
            .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
            .collect();
        let Some(&pos) = ctx
            .for_play(
                p,
                CardZone::Hand,
                ctx.pick_from_cards_prompt(opts, 1, 1, &PLAY_PICK),
            )?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(&index) = cands.get(pos) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
            payment: Payment::WithoutPaying,
            player: p,
            zone: Zone::Hand,
            index,
            trigger_on_play: true,
            then_grant: None,
            enters_suspended: false,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}
pub static CARD: CardDef = CardDef {
    number: "BT22-012",
    name: "ライズグレイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Black],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(4),
            cost: 3,
            name: Some("グレイモン"),
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["CS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::CYBORG, crate::TypeTrait::CS],
    properties: &[Property::Raid],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Digivolving]",
            "【進化時】",
            "【進化時】",
            "【进化时】",
        )),
        text: PromptText::new(
            "[When Digivolving] If you have 1 or fewer Tamers, from your hand and without paying the cost, you may play 1 red or black Tamer card with a play cost of 4 or less or 1 Tamer card with the [CS] trait.",
            "【進化時】自分のテイマーが1体以下なら、自分の手札から、赤/黒の登場コスト4以下のテイマーカードか特徴に「CS」を持つテイマーカード1枚をコストを支払わずに登場できる。",
            "【進化時】若我方馴獸師在1隻以下，從我方手牌中，1張紅色/黑色登場消耗值4以下的馴獸師卡或擁有「CS」特徵的馴獸師卡不需耗費消耗值即可登場。",
            "【进化时】若我方场上存在的驯兽师不多于1张，则可以从我方的手牌中，不支付费用登场1张登场费用不高于4的红色/黑色驯兽师卡牌或拥有“CS”特征的驯兽师卡牌。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_digivolving_play_tamer(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::SecurityAttack(1))],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A plain Red Lv.4 source (matches ONLY the Red Lv.4 cost-4 line → no cost-line ChooseMode).
    static SRC4: CardDef = CardDef {
        number: "T-SRC4",
        name: "Red4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static RED_TAMER: CardDef = CardDef {
        number: "T-RT",
        name: "Red Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving] with 0 Tamers: play a red play-cost-3 Tamer from hand for free.
    #[test]
    fn digivolving_plays_red_tamer_free() {
        let reg = Registry::new(vec![&CARD, &SRC4, &RED_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SRC4"])); // a Lv.4 [CS] Greymon source
        g.players[0].hand = vec!["BT22-012".into(), "T-RT".into()];
        g.players[0].deck = vec!["T-SRC4".into()]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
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
                .any(|i| i.stack_top().map(String::as_str) == Some("T-RT")),
            "the red play-cost-3 Tamer was played from hand for free"
        );
    }

    // Inherited ＜Security A. +1＞ while buried under a carrier (constant keyword).
    #[test]
    fn inherited_security_attack_present() {
        let reg = Registry::new(vec![&CARD, &SRC4]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT22-012", "T-SRC4"])); // carrier with RizeGreymon buried
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(1)),
            "inherited ＜Security A. +1＞ granted to the carrier"
        );
    }

    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(
            &CARD,
            Property::SecurityAttack(1),
        );
    }
}
