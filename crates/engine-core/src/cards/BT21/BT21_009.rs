//! BT21-009 Gatchmon（ガッチモン） — Digimon / Red / Lv.3 / DP 2000 / play 3 / Stnd./Appmon / Social / [Search]/[Hero].
//! Digivolve: Red Lv.2: Cost 0.
//! [Effect]
//!   [Special Digivolution Condition] [Digivolve] Lv.2 w/[Appmon]/[Hero] trait: Cost 0
//!   [Your Turn] [Once Per Turn] When this Digimon gets linked, if you have 1 or fewer Tamers, you may
//!     play 1 [Haru Shinkai] from your hand without paying the cost.
//!   [Link DP] +2000 DP
//! [Link Effect] ＜Link＞ [Appmon] trait: Cost 1. ＜Raid＞.
//! [Security] (none)
//! (no official Q&A)
//!
//! Q&A references: Q4528.

use crate::card_query::catalog::bt21_009 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt21_009::PLAY_GATE;
use crate::decision::prompt::catalog::bt21_009::PLAY_PICK;

/// The controller's battle-area Tamer count.
fn tamer_count(ctx: &Ctx) -> usize {
    ctx.game
        .battle(ctx.controller)
        .filter(|i| top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_tamer()))
        .count()
}

/// N7 `[Your Turn][Once Per Turn]` "when THIS Digimon gets linked, if ≤1 Tamer → play 1 [Haru Shinkai]
/// from hand for free".
fn when_linked_play_haru(ctx: &ActivationCtx) -> RunResult {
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
    if tamer_count(ctx) > 1 {
        return Ok(Outcome::Nothing); // "if you have 1 or fewer Tamers"
    }
    let p = ctx.controller;
    let cands: Vec<usize> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry
                .get(c)
                .is_some_and(|d| query::NAME_EXACT_1.matches(&d))
        })
        .map(|(i, _)| i)
        .collect();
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
    number: "BT21-009",
    name: "ガッチモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.2 w/[Appmon]/[Hero] trait: Cost 0 (an OR → two lines).
        DigivolveReq {
            level: Some(2),
            traits: &["アプモン"],
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(2),
            traits: &["ヒーロー"],
            cost: 0,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::SEARCH, crate::TypeTrait::HERO],
    attribute: Attribute::Social,
    form: Form::AppStandard,
    link_dp: 2000,
    link: Some(LinkReq {
        min_level: None,
        traits: &["アプモン"],
        name: None,
        cost: 1,
        name_exact: None,
        in_text: None,
    }),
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
            "[Your Turn] [Once Per Turn] When this Digimon gets linked, if you have 1 or fewer Tamers, you may play 1 [Haru Shinkai] from your hand without paying the cost.",
            "【自分のターン】[ターンに1回]このデジモンがリンクしたとき、自分のテイマーが1体以下なら、自分の手札から、「新海ハル」1枚をコストを支払わずに登場できる。",
            "【我方回合】［每回合1次］此數碼寶貝連線時，若我方馴獸師在1隻以下，從我方手牌中，1張「新海遙」不需耗費消耗值即可登場。",
            "【我方的回合】[每回合1次]当此数码宝贝进行链接时，若我方场上存在的驯兽师不多于1张，则可以从我方的手牌中，不支付费用登场1张“新海春”。",
        ),
    }],
    effects: &[Effect::new(
        When::AnyLinked,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| when_linked_play_haru(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Link,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Raid)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn base_dp_and_link_box() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["BT21-009"]));
        assert_eq!(crate::effective_dp(&g, &reg, 1), 2000, "base DP on top");
        assert_eq!(
            CARD.link.as_ref().map(|l| (l.traits, l.cost)),
            Some((&["アプモン"][..], 1)),
            "＜Link＞ [Appmon] cost 1"
        );
    }

    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        traits: &[crate::TypeTrait::APPMON],
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    #[test]
    fn link_raid_only_when_linked() {
        let reg = Registry::new(vec![&CARD, &TOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 20;
        g.players[0]
            .battle
            .push(inst(1, &["T-TOP"]).with_links(vec!["BT21-009".into()]));
        crate::persistent_test_support::assert_keyword_outcome(&g, &reg, 1, Property::Raid, true);
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Raid),
            "link ＜Raid＞"
        );
        g.players[0].battle = vec![inst(1, &["BT21-009", "T-TOP"])];
        assert!(!crate::has_keyword(&g, &reg, 1, Property::Raid));
    }

    #[test]
    fn special_digivolve_lines_are_or_split() {
        // Two trait lines (Appmon / Hero) + the printed red line; no dual-colour AND line.
        assert!(CARD.digivolve.iter().all(|r| r.colors.len() <= 1));
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["アプモン"] && r.cost == 0)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["ヒーロー"] && r.cost == 0)
        );
    }

    // A link card (Lv.3+ host req) plugged into a host, + a [Haru Shinkai] Tamer in hand.
    static LINKER: CardDef = CardDef {
        number: "T-LINK",
        name: "Linkmon",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(0),
        link: Some(LinkReq {
            min_level: Some(3),
            traits: &[],
            name: None,
            cost: 0,
            name_exact: None,
            in_text: None,
        }),
        ..CardDef::EMPTY
    };
    static HARU: CardDef = CardDef {
        number: "T-HARU",
        name: "新海ハル",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    // N7: a card is linked ONTO Gatchmon (the host) → with ≤1 Tamer, play [Haru Shinkai] free.
    #[test]
    fn linked_plays_haru_free_with_le1_tamer() {
        let reg = Registry::new(vec![&CARD, &LINKER, &HARU]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT21-009"])); // Gatchmon host (0 Tamers in play)
        g.players[0].hand = vec!["T-LINK".into(), "T-HARU".into()];
        g.players[0].deck = vec!["T-LINK".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Link {
            player: 0,
            source: LinkSource::Hand(0),
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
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
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.links().contains(&"T-LINK".to_string())),
            "the link card attached to Gatchmon"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-HARU")),
            "[Haru Shinkai] was played for free when Gatchmon got linked"
        );
    }
}
