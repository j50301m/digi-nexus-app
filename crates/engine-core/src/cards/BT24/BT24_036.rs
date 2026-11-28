//! BT24-036 Medicmon（メディックモン） — Digimon / Yellow / Lv.4 / DP 4000 / play 4 / Sup./Appmon / Life / [Medical].
//! Digivolve: 黄 Lv.3から2; 全 並から2 (rainbow circle; no color restriction).
//! [Effect]
//!   [Security] At the end of the battle, play this card without paying the cost.
//!   [On Play] [On Deletion] 1 of your opponent's Digimon gets -3000 DP for the turn.
//! [Link DP] DP+3000
//! [Link Condition] ＜Link＞ [Appmon] trait: Cost 2
//! [Link Effect] [On Deletion] 1 of your opponent's Digimon gets -5000 DP for the turn.
//! [Inherited] (none)
//! Q&A: Q5615 (Dec. 25, 2025 — answer since published; the old "empty in the scrape" note is
//!   retired): the link [On Deletion] "will only be pending activation for the Digimon card with
//!   that link card", and "if the deleted Digimon card with the effect that's pending activation
//!   leaves the trash, the [On Deletion] link effect that was pending activation can no longer be
//!   activated" — engine-wide (ruling ㊳: the pending anchors to the deleted top card's
//!   trash slot), nothing per-card.
//!
//! - App-card convention (BT21-043/BT22-035/BT23-022): the form words ("Sup.", "Appmon") fold into
//!   `traits`; the App attribute ("Life") is NOT an engine [`Attribute`] → `Attribute::Absent`, the word carried in `traits`.
//! - `[Security]` → `Op::PlayThisSecurityCardEndOfBattle` (O3, ST7-06/BT23-010 idiom).
//! - `[On Play]/[On Deletion]` (one body, two `ActiveAt::Top` entries): mandatory -3000 pick.
//! - `[Link Effect] [On Deletion]` (`ActiveAt::Link` + `When::OnDeletion`): fires when the linked
//!   host is deleted (§4-3-5 / Q5648) — M18 made `Sim::enqueue_deletion_triggers` scan the
//!   deleted instance's `links` for `ActiveAt::Link` `OnDeletion` boxes (enqueued with `iid: None`).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt24_036::DEBUFF_PICK;
use crate::decision::prompt::catalog::bt24_036::LINK_DEBUFF_PICK;

/// `[On Play]/[On Deletion]`: -3000 to 1 opponent Digimon for the turn (mandatory pick).
fn debuff_3000(ctx: &Ctx) -> RunResult {
    match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)? {
        Some(t) => Ok(Outcome::Sequence(vec![Op::ModifyDp {
            iid: t,
            delta: -3000,
            duration: Duration::ThisTurn,
        }])),
        None => Ok(Outcome::Nothing),
    }
}

/// `[Link Effect] [On Deletion]`: -5000 to 1 opponent Digimon for the turn (fires when the HOST is
/// deleted; this card reacts as its link card — live via M18 deletion-sweep-scans-`links`).
fn link_debuff_5000(ctx: &Ctx) -> RunResult {
    match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &LINK_DEBUFF_PICK)? {
        Some(t) => Ok(Outcome::Sequence(vec![Op::ModifyDp {
            iid: t,
            delta: -5000,
            duration: Duration::ThisTurn,
        }])),
        None => Ok(Outcome::Nothing),
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT24-036",
    name: "メディックモン",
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
    traits: &[crate::TypeTrait::MEDICAL],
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
                "[On Play] [On Deletion]",
                "【登場時】【消滅時】",
                "【登場時】【消滅時】",
                "【登场时】【消灭时】",
            )),
            text: PromptText::new(
                "[On Play] [On Deletion] 1 of your opponent's Digimon gets -3000 DP for the turn.",
                "【登場時】【消滅時】ターン終了まで、相手のデジモン1体をDP-3000。",
                "【登場時】【消滅時】在回合結束前，對方1隻數碼寶貝的DP值-3000。",
                "【登场时】【消灭时】直到回合结束为止，对方1只数码宝贝的DP-3000。",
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
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] 1 of your opponent's Digimon gets -5000 DP for the turn.",
                "【消滅時】ターン終了まで、相手のデジモン1体をDP-5000。",
                "【消滅時】在回合結束前，對方1隻數碼寶貝的DP值-5000。",
                "【消灭时】直到回合结束为止，对方1只数码宝贝的DP-5000。",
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
                run: |ctx| debuff_3000(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| debuff_3000(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Link,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| link_debuff_5000(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Attackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    // An effect-deletion driver (an Option that deletes 1 chosen Digimon).
    fn del_any(ctx: &Ctx) -> RunResult {
        let Some(t) = ctx.pick_digimon(crate::FilterData::any_digimon(), false)? else {
            return Ok(crate::OutcomeData::Nothing);
        };
        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
            iid: ctx.game.test_reference(t),
        }]))
    }
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deleter",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| del_any(ctx),
        })],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn data_lines() {
        assert_eq!(
            CARD.digivolve.len(),
            2,
            "includes the printed rainbow form route"
        );
        assert!(
            CARD.digivolve
                .iter()
                .filter(|r| !r.colors.is_empty())
                .all(|r| r.colors == [Color::Yellow] && r.level == Some(3) && r.cost == 2)
        );
        assert_eq!(CARD.link.as_ref().map(|l| l.cost), Some(2));
        assert_eq!(CARD.link_dp, 3000);
        assert!(test_base_traits(&CARD).any(|t| t == "アプモン"));
        // The [Link Effect][On Deletion] box exists in the ActiveAt::Link + OnDeletion shape the
        // M18 deletion sweep fires (proven live by link_on_deletion_debuffs_when_host_deleted).
        assert!(
            CARD.effects
                .iter()
                .any(|e| e.when == When::OnDeletion && e.active_at == ActiveAt::Link)
        );
    }

    // [Security]: at the end of the battle the card is played for free; its [On Play] then fires
    // (-3000 to the attacker).
    #[test]
    fn security_plays_at_end_of_battle_then_on_play_debuffs() {
        let reg = Registry::new(vec![&CARD, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1; // opponent (p1) attacks p0
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 0;
        g.next_iid = 30;
        g.players[1].battle.push(inst(1, &["T-ATK"]));
        g.players[0].security = vec!["BT24-036".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.first().copied().into_iter().collect()))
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
                .any(|i| i.stack_top().map(String::as_str) == Some("BT24-036")),
            "Medicmon was played from security at the end of the battle"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            7000 - 3000,
            "the end-of-battle [On Play] debuffed the attacker"
        );
    }

    // [On Play]: a normal play debuffs 1 opponent Digimon by -3000.
    #[test]
    fn on_play_debuffs() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT24-036".into()];
        g.players[1].battle.push(inst(20, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![20])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(crate::effective_dp(e.committed(), &reg, 20), 9000 - 3000);
    }

    // [On Deletion] (as the active top): an effect deletion fires the -3000.
    #[test]
    fn on_deletion_debuffs() {
        let reg = Registry::new(vec![&CARD, &OPP, &DELETER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT24-036"]));
        g.players[1].battle.push(inst(20, &["T-OPP"])); // the §4-22 red colour source + debuff target
        g.players[1].hand = vec!["T-DEL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1])) // the deleter targets Medicmon
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![20])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 1), "deleted");
        assert_eq!(
            crate::effective_dp(c, &reg, 20),
            9000 - 3000,
            "[On Deletion] debuffed 1 opponent Digimon"
        );
    }

    // [Link Effect][On Deletion] (M18): BT24-036 linked onto a host — deleting the host fires the
    // link box's -5000. Revert-proof: without the M18 `links` scan the box never fires (no debuff).
    #[test]
    fn link_on_deletion_debuffs_when_host_deleted() {
        let reg = Registry::new(vec![&CARD, &OPP, &DELETER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -3;
        g.next_iid = 40;
        // Player 0's host (iid 1) carries BT24-036 as a link card; player 1 deletes it.
        let mut host = inst(1, &["T-OPP"]);
        host.links_mut().push("BT24-036".into());
        g.players[0].battle.push(host);
        g.players[1].battle.push(inst(20, &["T-OPP"])); // §4-22 red source + the -5000 target
        g.players[1].hand = vec!["T-DEL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 12 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1])) // the deleter targets the host
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![20])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 20),
            9000 - 5000,
            "the deleted host's [Link Effect][On Deletion] applied -5000 (M18)"
        );
    }
}
