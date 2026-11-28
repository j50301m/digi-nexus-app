//! BT24-067 Hackmon（ハックモン） — Digimon / Purple / Lv.3 / DP 1000 / play 3 / Stnd./Appmon / System /
//!   [Hacking].
//! Digivolve: Purple Lv.2: Cost 0.
//! [Special Digivolution Condition] [Digivolve] Lv.2 w/[Appmon] trait: Cost 0
//! [Effect]
//!   [Your Turn] [Once Per Turn] When this Digimon gets linked, if you have 1 or fewer Tamers, you
//!     may play 1 [Rei Katsura] from your hand without paying the cost.
//! [Link DP] DP+2000
//! [Link Condition] ＜Link＞ [Appmon] trait: Cost 1
//! [Link Effect] ＜Retaliation＞ (When only this Digimon is deleted in battle, delete the Digimon it
//!   battled.)
//! [Inherited] (none) / [Security] (none)
//! (no official Q&A)

use crate::card_query::catalog::bt24_067 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt24_067::PLAY_REI_GATE;

/// "1 [Rei Katsura]" — the bare-bracket exact name (alias-aware).
fn rei_katsura(d: LiveCard<'_>) -> bool {
    query::NAME_EXACT_1.matches(&d)
}

/// `[Your Turn][OPT]` `When::AnyLinked` (host == self): if you have ≤1 Tamers, you may play 1
/// [Rei Katsura] from your hand for free.
fn on_self_linked(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::Linked { ref members } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !members
        .iter()
        .any(|m| Some(m.host.clone()) == ctx.self_iid.clone())
    {
        return Ok(Outcome::Nothing);
    }
    // "if you have 1 or fewer Tamers" — your battle-area Tamer instances, read live.
    let tamers = ctx
        .game
        .battle(ctx.controller)
        .filter(|i| top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_tamer()))
        .count();
    if tamers > 1 {
        return Ok(Outcome::Nothing);
    }
    play_one_card_from_zones_gated(ctx, &[Zone::Hand], rei_katsura, &PLAY_REI_GATE)
}

pub static CARD: CardDef = CardDef {
    number: "BT24-067",
    name: "ハックモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.2 w/[Appmon] trait: Cost 0.
        DigivolveReq {
            level: Some(2),
            cost: 0,
            traits: &["アプモン"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::HACKING],
    attribute: Attribute::System,
    form: Form::AppStandard,
    link: Some(LinkReq {
        min_level: None,
        traits: &["アプモン"],
        name: None,
        cost: 1,
        name_exact: None,
        in_text: None,
    }),
    link_dp: 2000,
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[Your Turn] [Once Per Turn]",
            "【自分のターン】[ターンに1回]",
            "【我方回合】［每回合1次］",
            "【我方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[Your Turn] [Once Per Turn] When this Digimon gets linked, if you have 1 or fewer Tamers, you may play 1 [Rei Katsura] from your hand without paying the cost.",
            "【自分のターン】[ターンに1回]このデジモンがリンクしたとき、自分のテイマーが1体以下なら、自分の手札から、「桂レイ」1枚をコストを支払わずに登場できる。",
            "【我方回合】［每回合1次］此數碼寶貝連線時，若我方馴獸師在1隻以下，從我方手牌中，1張「桂黎」不需耗費消耗值即可登場。",
            "【我方的回合】[每回合1次]当此数码宝贝进行链接时，若我方场上存在的驯兽师不多于1张，则可以从我方的手牌中，不支付费用登场1张“桂零”。",
        ),
    }],
    effects: &[Effect::new(
        When::AnyLinked,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| on_self_linked(ctx),
        },
    )],
    // [Link Effect] ＜Retaliation＞ — while a link card, the host gains ＜Retaliation＞.
    persistent: &[Persistent {
        active_at: ActiveAt::Link,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Retaliation)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static REI: CardDef = CardDef {
        number: "T-REI",
        name: "桂レイ",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static APPCARD: CardDef = CardDef {
        number: "T-APP",
        name: "Appmonmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::APPMON],
        link: Some(LinkReq {
            min_level: None,
            traits: &["アプモン"],
            name: None,
            cost: 1,
            name_exact: None,
            in_text: None,
        }),
        link_dp: 1000,
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::APPMON],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Your Turn][OPT]: linking a card onto Hackmon (0 Tamers on the field) plays the hand
    // [Rei Katsura] for free.
    #[test]
    fn getting_linked_plays_rei_katsura() {
        let reg = Registry::new(vec![&CARD, &REI, &APPCARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT24-067"]));
        g.players[0].hand = vec!["T-APP".into(), "T-REI".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Link {
            player: 0,
            source: LinkSource::Hand(0),
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } => {
                    assert_eq!(options, vec!["T-REI".to_string()], "only the [Rei Katsura]");
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-REI")),
            "the [Rei Katsura] entered the field for free"
        );
        assert_eq!(c.memory, 4, "only the link cost 1 was paid (5 → 4)");
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid == 1 && i.links().len() == 1),
            "Hackmon got linked"
        );
    }

    // The "1 or fewer Tamers" gate: with 2 Tamers already on the field, the box never offers the
    // play.
    #[test]
    fn two_tamers_block_the_play() {
        let reg = Registry::new(vec![&CARD, &REI, &APPCARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT24-067"]));
        g.players[0].battle.push(inst(2, &["T-REI"]));
        g.players[0].battle.push(inst(3, &["T-REI"]));
        g.players[0].hand = vec!["T-APP".into(), "T-REI".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Link {
            player: 0,
            source: LinkSource::Hand(0),
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-REI".to_string()),
            "the hand Rei stayed put"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .filter(|i| i.stack_top().map(String::as_str) == Some("T-REI"))
                .count(),
            2,
            "no third Tamer was played"
        );
    }

    // [Link Effect] ＜Retaliation＞: while Hackmon is a link card, the host has ＜Retaliation＞.
    #[test]
    fn link_grants_host_retaliation() {
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.next_iid = 30;
        let mut host = inst(1, &["T-HOST"]);
        host.links_mut().push("BT24-067".into());
        g.players[0].battle.push(host);
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::Retaliation,
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Retaliation),
            "[Link Effect] ＜Retaliation＞"
        );
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            4000 + 2000,
            "[Link DP] +2000"
        );
    }
}
