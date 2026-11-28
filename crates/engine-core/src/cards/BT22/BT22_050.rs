//! BT22-050 Roamon（ロアモン） — Digimon / Green / Lv.4 / DP 4000 / play 4 / Sup./Appmon / Tool / [Voice Change].
//! Digivolve: 緑 Lv.3から2; 全 並から2 (rainbow circle; no color restriction).
//! [Effect]
//!   [Security] At the end of the battle, play this card without paying the cost.
//!   [On Play] [When Digivolving] Suspend 1 of your opponent's Digimon.
//! [Link DP] +3000 DP
//! [Link Condition] ＜Link＞ [Appmon] trait: Cost 2
//! [Link Effect] [When Linking] Suspend 1 of your opponent's Digimon.
//! [Inherited] (none)
//! [Security] (see [Security] above)
//!
//! - "Tool" is not a §2-6 `Attribute` → `Attribute::Absent`, the word carried in `traits`; the "Sup./Appmon" form folds into the
//!   `Sup.`/`Appmon` traits (BT22-009 idiom) on top of the [Voice Change] type.
//! - effect[0] `[Security]` (`Op::PlayThisSecurityCardEndOfBattle`, BT22-009 idiom): the revealed
//!   Roamon fights its §13-1-8-3 Security-Digimon battle, then is played free (firing its `[On Play]`).
//! - effect[1]/[2] `[On Play]`/`[When Digivolving]` + effect[3] inherited `[When Linking]`
//!   (`ActiveAt::Link`) share `suspend_one_opp`: suspend 1 opponent Digimon (BT1-070 idiom —
//!   `Op::Suspend` is a no-op on an already-suspended target, so no `.suspended(false)` filter).
//! - `[Link DP] +3000` = `link_dp: 3000`; `[Link Condition]` = ＜Link＞ [Appmon] host trait cost 2.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt22_050::SUSPEND_PICK;

/// "Suspend 1 of your opponent's Digimon" — shared by `[On Play]`/`[When Digivolving]`/`[When Linking]`.
fn suspend_one_opp(ctx: &Ctx) -> RunResult {
    let target = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SUSPEND_PICK)?;
    Ok(Outcome::Sequence(
        target.into_iter().map(|iid| Op::Suspend { iid }).collect(),
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT22-050",
    name: "ロアモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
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
    traits: &[crate::TypeTrait::VOICE_CHANGE],
    attribute: Attribute::Tool,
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
                "[On Play] [When Digivolving] Suspend 1 of your opponent's Digimon.",
                "【登場時】【進化時】相手のデジモン1体をレストさせる。",
                "【登場時】【進化時】使對方1隻數碼寶貝休息。",
                "【登场时】【进化时】将对方的1只数码宝贝转换为休息状态。",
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
                "[When Linking] Suspend 1 of your opponent's Digimon.",
                "【リンク時】相手のデジモン1体をレストさせる。",
                "【連線時】使對方1隻數碼寶貝休息。",
                "【链接时】将对方的1只数码宝贝转换为休息状态。",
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
                run: |_| Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCardEndOfBattle])),
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| suspend_one_opp(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| suspend_one_opp(ctx),
            },
        ),
        Effect::new(
            When::WhenLinking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Link,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| suspend_one_opp(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // An [Appmon] host with a ＜Link＞ box (Roamon plugs into it as a link card).
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        traits: &[crate::TypeTrait::APPMON],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    static WEAK: CardDef = CardDef {
        number: "T-WK",
        name: "Weakmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    // [Security] (effect index 0, BT22-009 idiom): the attacker loses the security battle, then
    // Roamon plays itself for free.
    #[test]
    fn security_battle_then_play() {
        let reg = Registry::new(vec![&CARD, &WEAK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-WK"])); // attacker, 3000 (≤ Roamon's 4000)
        g.players[1].security = vec!["BT22-050".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[],
        );
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT22-050"))
        );
        assert_eq!(c.players[1].security.len(), 0);
    }

    // A Green Lv.3 body — the printed digivolve line's source.
    static SRC: CardDef = CardDef {
        number: "T-SRC",
        name: "Srcmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    // [When Digivolving] (effect index 2): digivolving into Roamon suspends 1 opponent Digimon.
    #[test]
    fn when_digivolving_suspends_opponent() {
        let reg = Registry::new(vec![&CARD, &FOE, &SRC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SRC"]));
        g.players[0].hand = vec!["BT22-050".into()];
        g.players[0].deck = vec!["T-SRC".into()]; // §8-1-3 digivolve draw
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Iids(vec![10])],
        );
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| i.suspended),
            "the opponent Digimon was suspended on digivolve"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.stack()),
            Some(vec!["T-SRC".to_string(), "BT22-050".to_string()]),
            "Roamon stacked on top of its source"
        );
        assert_eq!(c.memory, 5 - 2, "digivolve cost 2");
    }

    // [On Play]: playing Roamon suspends an opponent Digimon.
    #[test]
    fn on_play_suspends_opponent() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT22-050".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| i.suspended),
            "the opponent Digimon was suspended"
        );
    }

    // [When Linking]: linking Roamon into an [Appmon] host suspends an opponent Digimon + [Link DP] +3000.
    #[test]
    fn when_linking_suspends_and_link_dp() {
        let reg = Registry::new(vec![&CARD, &FOE, &HOST]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-HOST"]));
        g.players[0].hand = vec!["BT22-050".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"]));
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
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| i.suspended),
            "the opponent Digimon was suspended on link"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            6000 + 3000,
            "[Link DP] +3000 applied"
        );
    }
}
