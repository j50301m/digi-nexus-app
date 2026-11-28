//! BT23-052 Consulmon（コンサルモン） — Digimon / Black / Lv.4 / DP 4000 / play 4 / Sup./Appmon / Life / [Saving].
//! Digivolve: 黒 Lv.3から2; 全 並から2 (rainbow circle; no color restriction).
//! [Effect]
//!   [Security] At the end of the battle, play this card without paying the cost.
//!   [On Play] [When Digivolving] 1 of your opponent's Digimon can't attack players until their
//!     turn ends.
//! [Link DP] +3000 DP
//! [Link Condition] ＜Link＞ [Appmon] trait: Cost 2 (Plug this card from the hand or battle area
//!   sideways into the specified Digimon in the battle area.)
//! [Link Effect] [When Linking] This Digimon gains ＜Reboot＞ and ＜Blocker＞ until your opponent's
//!   turn ends.
//! [Inherited] (see [Link] boxes above)
//! [Security] (see [Security] above)
//! Q&A: (no official Q&A)
//!
//! References: §13-1-8-3, §2-6.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt23_052::NO_ATTACK_PICK;

/// `[On Play]`/`[When Digivolving]`: 1 opponent Digimon can't attack players until their turn ends.
fn lock_attack_players(ctx: &Ctx) -> RunResult {
    match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &NO_ATTACK_PICK)? {
        Some(target) => Ok(Outcome::Sequence(vec![Op::Restrict {
            iid: target,
            restriction: Restriction::AttackPlayers,
            duration: until_their_turn_end(ctx),
        }])),
        None => Ok(Outcome::Nothing),
    }
}

/// `[When Linking]`: "This Digimon" (the linked HOST — `self_iid`) gains ＜Reboot＞ and ＜Blocker＞
/// until the opponent's turn ends.
fn when_linking_grant(ctx: &Ctx) -> RunResult {
    let Some(host) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let duration = until_their_turn_end(ctx);
    Ok(Outcome::Sequence(vec![
        Op::GrantKeyword {
            targets: vec![host.clone()],
            keyword: Kw::Reboot,
            duration: duration.clone(),
        },
        Op::GrantKeyword {
            targets: vec![host],
            keyword: Kw::Blocker,
            duration,
        },
    ]))
}

pub static CARD: CardDef = CardDef {
    number: "BT23-052",
    name: "コンサルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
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
    traits: &[crate::TypeTrait::SAVING],
    attribute: Attribute::Life,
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
                "[On Play] [When Digivolving] 1 of your opponent's Digimon can't attack players until their turn ends.",
                "【登場時】【進化時】相手のターン終了まで、相手のデジモン1体はプレイヤーにアタックできない。",
                "【登場時】【進化時】在對方回合結束前，對方1隻數碼寶貝無法攻擊玩家。",
                "【登场时】【进化时】直到对方的回合结束为止，对方的1只数码宝贝无法攻击玩家。",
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
                "[When Linking] This Digimon gains ＜Reboot＞ and ＜Blocker＞ until your opponent's turn ends.",
                "【リンク時】相手のターン終了まで、このデジモンは≪再起動≫と≪ブロッカー≫を得る。",
                "【連線時】在對方回合結束前，此數碼寶貝獲得《再起動》和《格擋》。",
                "【链接时】直到对方的回合结束为止，此数码宝贝获得《重启》和《阻挡者》效果。",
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
                run: |ctx| lock_attack_players(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| lock_attack_players(ctx),
            },
        ),
        Effect::new(
            When::WhenLinking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Link,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_linking_grant(ctx),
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
    // An [Appmon] host for the ＜Link＞ box.
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        traits: &[crate::TypeTrait::APPMON],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Security]: at the end of the battle, play this card without paying the cost.
    #[test]
    fn security_plays_at_end_of_battle() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = -3;
        g.next_iid = 40;
        g.players[1].battle.push(inst(20, &["T-FOE"]));
        g.players[0].security = vec!["BT23-052".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 20,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![20])),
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
                .any(|i| i.stack_top().map(String::as_str) == Some("BT23-052")),
            "Consulmon played from security at the end of the battle"
        );
    }

    // [On Play]: the chosen opponent Digimon carries Restrict(AttackPlayers).
    #[test]
    fn on_play_locks_attacking_players() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT23-052".into()];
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
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            crate::collect_modifiers(c, &reg, 10)
                .contains(&Modifier::Restrict(Restriction::AttackPlayers)),
            "the opponent Digimon can't attack players"
        );
    }

    // [When Digivolving]: the identical restrict body, driven via Action::Digivolve.
    #[test]
    fn when_digivolving_locks_attacking_players() {
        static SRC3: CardDef = CardDef {
            number: "T-SRC3",
            name: "Src3mon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(2),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC3, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 4;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-SRC3"]));
        g.players[0].hand = vec!["BT23-052".into()];
        g.players[0].deck = vec!["T-SRC3".into(); 2]; // §8-1-3 digivolve draw
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![10]));
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            crate::collect_modifiers(e.committed(), &reg, 10)
                .contains(&Modifier::Restrict(Restriction::AttackPlayers)),
            "digivolving locked the opponent Digimon out of attacking players"
        );
    }

    // [When Linking]: linking Consulmon into an [Appmon] host grants the HOST ＜Reboot＞ +
    // ＜Blocker＞ and the [Link DP] +3000.
    #[test]
    fn when_linking_grants_host_reboot_and_blocker() {
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-HOST"]));
        g.players[0].hand = vec!["BT23-052".into()];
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
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Reboot),
            "the host gained ＜Reboot＞"
        );
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Blocker),
            "the host gained ＜Blocker＞"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            6000 + 3000,
            "[Link DP] +3000 applied"
        );
    }
}
