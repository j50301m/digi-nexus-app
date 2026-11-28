//! BT22-030 Musimon（ミュージモン） — Digimon / Yellow / Lv.3 / DP 2000 / play 3 / Stnd./Appmon / Entertainment / [Music].
//! Digivolve: Yellow Lv.2: Cost 0.
//! [Effect]
//!   [Special Digivolution Condition] [Digivolve] Lv.2 w/[Appmon] trait: Cost 0
//!   [Your Turn] [Once Per Turn] When this Digimon gets linked, if you have 1 or fewer Tamers, you may
//!     play 1 [Torajiro Asuka] from your hand without paying the cost.
//!   [Link DP] +2000 DP
//!   [Link Condition] ＜Link＞ [Appmon] trait: Cost 1
//!   [Link Effect] [When Attacking] [Once Per Turn] 1 of your opponent's Digimon gets -2000 DP for the turn.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: (no official Q&A)
//!
//! - digivolve: printed yellow Lv.2 cost 0 (DB) PLUS the special colourless trait line "Lv.2 w/[Appmon]: cost 0".
//!
//! References: §2, §2-6.

use crate::card_query::catalog::bt22_030 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt22_030::DEBUFF_PICK;
use crate::decision::prompt::catalog::bt22_030::PLAY_GATE;

fn is_torajiro(d: LiveCard<'_>) -> bool {
    query::NAME_EXACT_1.matches(&d)
}

/// The controller's battle-area Tamer count ("1 or fewer Tamers").
fn tamer_count(ctx: &Ctx) -> usize {
    ctx.game
        .battle(ctx.controller)
        .filter(|i| top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_tamer()))
        .count()
}

fn when_linked(ctx: &ActivationCtx) -> RunResult {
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
    play_one_card_from_zones_gated(ctx, &[Zone::Hand], is_torajiro, &PLAY_GATE)
}

/// `[Link Effect] [When Attacking]`: 1 opponent Digimon gets −2000 DP for the turn.
fn link_when_attacking(ctx: &Ctx) -> RunResult {
    let Some(t) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)? else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid: t,
        delta: -2000,
        duration: Duration::ThisTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT22-030",
    name: "ミュージモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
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
    // [Music] (digi-type) + [Appmon] (form) + [Entertainment] (attribute, carried as a trait).
    traits: &[crate::TypeTrait::MUSIC],
    attribute: Attribute::Entertainment,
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
                "[Your Turn] [Once Per Turn] When this Digimon gets linked, if you have 1 or fewer Tamers, you may play 1 [Torajiro Asuka] from your hand without paying the cost.",
                "【自分のターン】[ターンに1回]このデジモンがリンクしたとき、自分のテイマーが1体以下なら、自分の手札から、「飛鳥虎次郎」1枚をコストを支払わずに登場できる。",
                "【我方回合】［每回合1次］此數碼寶貝連線時，若我方馴獸師在1隻以下，從我方手牌中，1張「飛鳥虎次郎」不需耗費消耗值即可登場。",
                "【我方的回合】[每回合1次]当此数码宝贝进行链接时，若我方场上存在的驯兽师不多于1张，则可以从我方的手牌中，不支付费用登场1张“飞鸟虎次郎”。",
            ),
        },
        EffectText {
            passive: &[],
            id: "link-1",
            registrations: &[1],
            section: EffectSection::Link,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] 1 of your opponent's Digimon gets -2000 DP for the turn.",
                "【アタック時】[ターンに1回]ターン終了まで、相手のデジモン1体をDP-2000。",
                "【攻擊時】［每回合1次］在回合結束前，對方1隻數碼寶貝的DP值-2000。",
                "【攻击时】[每回合1次]直到回合结束为止，对方1只数码宝贝的DP-2000。",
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
                run: |ctx| when_linked(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Link,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| link_when_attacking(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TORAJIRO: CardDef = CardDef {
        number: "T-TOR",
        name: "飛鳥虎次郎",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A LINK CARD (has its own [Link] box) that plugs into an [Appmon] host — used to make Musimon
    // "get linked".
    static LINKER: CardDef = CardDef {
        number: "T-LINK",
        name: "Linkermon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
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

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        traits: &[crate::TypeTrait::APPMON],
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    // [Link Effect][When Attacking][Once Per Turn] (effect index 1): with Musimon linked onto an
    // [Appmon] host, the host attacking gives 1 opponent Digimon -2000 DP for the turn.
    #[test]
    fn link_when_attacking_debuffs_opponent() {
        let reg = Registry::new(vec![&CARD, &HOST, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-HOST"])); // the [Appmon] host
        g.players[0].hand = vec!["BT22-030".into()]; // Musimon as a link card
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        g.players[1].security = vec!["T-OPP".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Link {
                player: 0,
                source: LinkSource::Hand(0),
                target: 1,
            },
            &[],
        );
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Iids(vec![10])],
        );
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            3000,
            "opponent at 5000 - 2000 = 3000 for the turn"
        );
    }

    #[test]
    fn appmon_traits_and_link() {
        assert!(crate::test_base_traits(&CARD).any(|t| t == "アプモン"));
        assert!(crate::test_base_traits(&CARD).any(|t| t == "エンタメ"));
        assert_eq!(CARD.link_dp, 2000);
        assert_eq!(CARD.link.as_ref().map(|l| l.cost), Some(1));
    }

    // [Your Turn] when Musimon (the host) gets linked with 0 Tamers → play [Torajiro Asuka] for free.
    #[test]
    fn when_linked_plays_torajiro() {
        // Musimon is itself an [Appmon] Digimon → it can be a link TARGET (host). Link a separate
        // [Appmon] link card onto it (host == Musimon iid 1) so Musimon "gets linked".
        let reg = Registry::new(vec![&CARD, &LINKER, &TORAJIRO]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT22-030"])); // Musimon (host, [Appmon])
        g.players[0].hand = vec!["T-LINK".into(), "T-TOR".into()]; // link T-LINK onto Musimon
        g.players[0].deck = vec!["T-LINK".into(); 2];
        let mut e = Engine::new(g, &reg);
        // Link the [Appmon] link card (hand idx 0) onto Musimon (iid 1) → Musimon "gets linked".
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
                .any(|i| i.stack_top().map(String::as_str) == Some("T-TOR")),
            "[Torajiro Asuka] was played for free when Musimon got linked"
        );
    }
}
