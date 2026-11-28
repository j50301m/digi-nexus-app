//! BT23-016 Dokamon（ドカモン） — Digimon / Blue / Lv.3 / DP 2000 / play 3 / Stnd./Appmon / Game / [Action].
//! Digivolve: Blue Lv.2: Cost 0.
//! [Special Digivolution Condition] [Digivolve] Lv.2 w/[Appmon] trait: Cost 0.
//! [Effect]
//!   [Your Turn] [Once Per Turn] When this Digimon gets linked, if you have 1 or fewer Tamers, you
//!     may play 1 [Eri Karan] from your hand without paying the cost.
//! [Link DP] +2000 DP
//! [Link Condition] ＜Link＞ [Appmon] trait: Cost 1 (Plug this card from the hand or battle area
//!   sideways into the specified Digimon in the battle area.)
//! [Link Effect] [When Linking] ＜Draw 1＞ (Draw 1 card from your deck.)
//! [Inherited] (none) / [Security] (none)
//! (no official Q&A)
//!
//! - digivolve: the printed Blue Lv.2 cost-0 line PLUS the special "Lv.2 w/[Appmon] trait: Cost 0".

use crate::card_query::catalog::bt23_016 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt23_016::PLAY_GATE;
use crate::decision::prompt::catalog::bt23_016::PLAY_PICK;

/// The controller's battle-area Tamer count.
fn tamer_count(ctx: &Ctx) -> usize {
    ctx.game
        .battle(ctx.controller)
        .filter(|i| top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_tamer()))
        .count()
}

/// `[Your Turn][Once Per Turn]` "when THIS Digimon gets linked, if ≤1 Tamer → you may play 1
/// [Eri Karan] from hand for free".
fn when_linked_play_eri(ctx: &ActivationCtx) -> RunResult {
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
    number: "BT23-016",
    name: "ドカモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(2),
            traits: &["アプモン"],
            cost: 0,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::ACTION],
    attribute: Attribute::Game,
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
    effect_texts: &[
        EffectText {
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
                "[Your Turn] [Once Per Turn] When this Digimon gets linked, if you have 1 or fewer Tamers, you may play 1 [Eri Karan] from your hand without paying the cost.",
                "【自分のターン】[ターンに1回]このデジモンがリンクしたとき、自分のテイマーが1体以下なら、自分の手札から、「花嵐エリ」1枚をコストを支払わずに登場できる。",
                "【我方回合】［每回合1次］此數碼寶貝連線時，若我方馴獸師在1隻以下，從我方手牌中，1張「花嵐繪里」不需耗費消耗值即可登場。",
                "【我方的回合】[每回合1次]当此数码宝贝进行链接时，若我方场上存在的驯兽师不多于1张，则可以从我方的手牌中，不支付费用登场1张“花岚惠理”。",
            ),
        },
        EffectText {
            passive: &[],
            id: "link-1",
            registrations: &[1],
            section: EffectSection::Link,
            heading: Some(PromptText::new(
                "[When Linking]",
                "【リンク時】",
                "【連線時】",
                "【链接时】",
            )),
            text: PromptText::new(
                "[When Linking] ＜Draw 1＞ (Draw 1 card from your deck.)",
                "【リンク時】≪1ドロー≫（自分のデッキからカードを1枚引く）",
                "【連線時】《1抽》（從我方的卡組中抽取1張卡片）",
                "【链接时】《抽1张卡》（从我方的卡组上方抽取1张卡牌）",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::AnyLinked,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| when_linked_play_eri(ctx),
            },
        ),
        // [Link Effect] [When Linking] ＜Draw 1＞.
        Effect::new(
            When::WhenLinking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Link,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(Outcome::Sequence(vec![Op::Draw {
                        player: ctx.controller,
                        n: 1,
                    }]))
                },
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // An [Appmon] host Dokamon's own [Link] box can plug into.
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::APPMON],
        ..CardDef::EMPTY
    };
    // A link card whose condition matches Dokamon (Lv.3+ host) — plugged INTO Dokamon.
    static LINKER: CardDef = CardDef {
        number: "T-LINK",
        name: "Linkmon",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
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
    static ERI: CardDef = CardDef {
        number: "T-ERI",
        name: "花嵐エリ",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    // [Your Turn][OPT]: a card is linked ONTO Dokamon (the host) → with ≤1 Tamer, play [Eri Karan]
    // from hand for free.
    #[test]
    fn linked_plays_eri_free_with_le1_tamer() {
        let reg = Registry::new(vec![&CARD, &LINKER, &ERI]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT23-016"])); // Dokamon host (0 Tamers in play)
        g.players[0].hand = vec!["T-LINK".into(), "T-ERI".into()];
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
            "the link card attached to Dokamon"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-ERI")),
            "[Eri Karan] was played for free when Dokamon got linked"
        );
    }

    // With 2 Tamers already in play the "1 or fewer Tamers" gate fails — no play offered.
    #[test]
    fn no_play_with_two_tamers() {
        let reg = Registry::new(vec![&CARD, &LINKER, &ERI]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT23-016"]));
        g.players[0].battle.push(inst(2, &["T-ERI"]));
        g.players[0].battle.push(inst(3, &["T-ERI"]));
        g.players[0].hand = vec!["T-LINK".into(), "T-ERI".into()];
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
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-ERI".to_string()),
            "with 2 Tamers the [Eri Karan] stays in hand"
        );
    }

    // [Link Effect] [When Linking]: Dokamon linked from the hand onto an [Appmon] host → Draw 1.
    #[test]
    fn when_linking_draws_one() {
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-HOST"]));
        g.players[0].hand = vec!["BT23-016".into()];
        g.players[0].deck = vec!["T-HOST".into(), "T-HOST".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Link {
            player: 0,
            source: LinkSource::Hand(0),
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.links().contains(&"BT23-016".to_string())),
            "Dokamon linked onto the [Appmon] host"
        );
        assert_eq!(c.players[0].deck.len(), 1, "＜Draw 1＞ on linking");
        assert_eq!(
            c.players[0].hand.len(),
            1,
            "the drawn card replaced the linked Dokamon in hand"
        );
        assert_eq!(c.memory, 4, "the link cost 1 was paid");
    }
}
