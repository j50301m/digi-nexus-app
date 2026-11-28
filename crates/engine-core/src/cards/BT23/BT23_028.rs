//! BT23-028 Coordemon（コーデモン） — Digimon / Yellow / Lv.4 / DP 4000 / play 4 / Sup./Appmon / Entertainment /
//!   [Coordinate].
//! Digivolve: 黄 Lv.3から2; 全 並から2 (rainbow circle; no color restriction).
//! [Effect]
//!   [Security] At the end of the battle, play this card without paying the cost.
//!   [On Play] [When Digivolving] 1 of your opponent's Digimon gets -3000 DP for the turn.
//! [Link DP] +3000 DP
//! [Link Condition] ＜Link＞ [Appmon] trait: Cost 2 (Plug this card from the hand or battle area
//!   sideways into the specified Digimon in the battle area.)
//! [Link Effect] [When Linking] Until your opponent's turn ends, 1 of their Digimon can't activate
//!   [When Digivolving] effects.
//! [Inherited] (none)
//! [Security effect box] (none beyond the [Security] play above)
//! Q&A: Q5258-Q5262 — the "can't activate [When Digivolving]" restriction semantics (no trigger, no
//!   effect-driven activation, no "by"-only processing, a suppressed timing doesn't spend the OPT) —
//!   all engine-fixed (`Restriction::WhenDigivolvingEffects`, the ST22-04 N7 mechanism).
//!
//! - BT21 App-card convention: the form pieces ("Sup.", "Appmon") + the App attribute
//!   ("Entertainment") are folded into `traits`; `attribute`/`form` stay Unknown.
//! - `[Security]` = the O3 end-of-battle self-play (`Op::PlayThisSecurityCardEndOfBattle`).
//! - `[On Play]/[When Digivolving]`: mandatory pick — 1 opponent Digimon -3000 DP `ThisTurn`.
//! - `[Link Effect] [When Linking]` (`ActiveAt::Link`, host acting): 1 opponent Digimon gets
//!   `Restriction::WhenDigivolvingEffects` until THEIR turn ends (`until_their_turn_end`).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt23_028::DEBUFF_PICK;
use crate::decision::prompt::catalog::bt23_028::RESTRICT_PICK;

/// `[Security]`: at the end of the battle, play this card for free (O3).
fn security_play(_ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCardEndOfBattle]))
}

/// `[On Play]/[When Digivolving]`: 1 opponent Digimon -3000 DP for the turn (mandatory).
fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)? {
            Some(t) => Outcome::Sequence(vec![Op::ModifyDp {
                iid: t,
                delta: -3000,
                duration: Duration::ThisTurn,
            }]),
            None => Outcome::Nothing,
        },
    )
}

/// `[Link Effect] [When Linking]`: 1 opponent Digimon can't activate `[When Digivolving]` effects
/// until their turn ends.
fn link_when_linking(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &RESTRICT_PICK)? {
            Some(t) => Outcome::Sequence(vec![Op::Restrict {
                iid: t,
                restriction: Restriction::WhenDigivolvingEffects,
                duration: until_their_turn_end(ctx),
            }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT23-028",
    name: "コーデモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        // Printed rainbow circle: any-color 並, cost 2. Form is a trait.
        DigivolveReq {
            traits: &["並"],
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::COORDINATE],
    attribute: Attribute::Entertainment,
    form: Form::AppSuper,
    link: Some(LinkReq {
        min_level: None,
        traits: &["アプモン"],
        name: None,
        cost: 2,
        name_exact: None,
        in_text: None,
    }),
    link_dp: 3000,
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] 1 of your opponent's Digimon gets -3000 DP for the turn.",
                "【登場時】【進化時】ターン終了まで、相手のデジモン1体をDP-3000。",
                "【登場時】【進化時】在回合結束前，對方1隻數碼寶貝的DP值-3000。",
                "【登场时】【进化时】直到回合结束为止，对方1只数码宝贝的DP-3000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-play-after-battle",
            registrations: &[0],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] At the end of the battle, play this card without paying the cost.",
                "【セキュリティ】バトル終了時、このカードをコストを支払わずに登場させる。",
                "【安全區】對戰結束時，這張卡片不需耗費消耗值即可登場。",
                "【安防】当战斗结束时，不支付费用登场此卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "link-1",
            registrations: &[3],
            section: EffectSection::Link,
            heading: Some(PromptText::new(
                "[When Linking]",
                "【リンク時】",
                "【連線時】",
                "【链接时】",
            )),
            text: PromptText::new(
                "[When Linking] Until your opponent's turn ends, 1 of their Digimon can't activate [When Digivolving] effects.",
                "【リンク時】相手のターン終了まで、相手のデジモン1体の【進化時】効果は発揮しない。",
                "【連線時】在對方回合結束前，對方1隻數碼寶貝不會發揮【進化時】效果。",
                "【链接时】直到对方的回合结束为止，对方的1只数码宝贝不发动【进化时】效果。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_play(ctx),
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenLinking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Link,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| link_when_linking(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::APPMON],
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn data_lines() {
        assert_eq!(CARD.link_dp, 3000);
        assert_eq!(CARD.link.as_ref().map(|l| l.cost), Some(2));
        assert_eq!(
            CARD.digivolve.len(),
            2,
            "includes the printed rainbow form route"
        );
        assert!(
            test_base_traits(&CARD).any(|t| t == "アプモン"),
            "the App-card trait convention"
        );
    }

    // [Security]: at the end of the battle, play this card without paying the cost.
    #[test]
    fn security_plays_at_end_of_battle() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = -3;
        g.next_iid = 40;
        g.players[1].battle.push(inst(20, &["T-OPP"]));
        g.players[0].security = vec!["BT23-028".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 20,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.first().copied().into_iter().collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT23-028")),
            "Coordemon played from security at the end of the battle"
        );
    }

    // [When Digivolving]: the identical -3000 DP debuff, driven via Action::Digivolve.
    #[test]
    fn when_digivolving_debuffs_opponent_digimon() {
        static SRC3: CardDef = CardDef {
            number: "T-SRC3",
            name: "Src3mon",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(2),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC3, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 4;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-SRC3"]));
        g.players[0].hand = vec!["BT23-028".into()];
        g.players[0].deck = vec!["T-SRC3".into(); 2]; // §8-1-3 digivolve draw
        g.players[1].battle.push(inst(20, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![20]));
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 20),
            4000,
            "7000 - 3000"
        );
    }

    // [On Play]: the picked opponent Digimon gets -3000 for the turn.
    #[test]
    fn on_play_debuffs_opponent_digimon() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT23-028".into()];
        g.players[1].battle.push(inst(20, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![20])), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 1, "play cost 4 paid (5 → 1)");
        assert_eq!(crate::effective_dp(c, &reg, 20), 4000, "7000 - 3000");
    }

    // [Link Effect] [When Linking]: linking Coordemon onto an [Appmon] host restricts 1 opponent
    // Digimon's [When Digivolving] effects until their turn ends.
    #[test]
    fn link_effect_restricts_when_digivolving() {
        let reg = Registry::new(vec![&CARD, &HOST, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-HOST"]));
        g.players[0].hand = vec!["BT23-028".into()];
        g.players[1].battle.push(inst(20, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Link {
            player: 0,
            source: LinkSource::Hand(0),
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![20])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(c.memory, 3, "link cost 2 paid (5 → 3)");
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(host.links().len(), 1, "Coordemon linked onto the host");
        let mods = crate::collect_modifiers(c, &reg, 20);
        assert!(
            mods.contains(&Modifier::Restrict(Restriction::WhenDigivolvingEffects)),
            "the picked Digimon can't activate [When Digivolving] effects"
        );
        assert!(
            crate::effective_dp(c, &reg, 1) >= 4000 + 3000,
            "the host gains the +3000 [Link DP]"
        );
    }
}
