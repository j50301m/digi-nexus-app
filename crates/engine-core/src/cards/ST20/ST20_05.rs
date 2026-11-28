//! ST20-05 Gatomon（テイルモン） — Yellow Digimon, Lv.4, DP 4000, play cost 4, Champion,
//! [Holy Beast][ADVENTURE], Vaccine.
//! Digivolve: (a) [Special Digivolution Condition] Lv.3 w/[ADVENTURE] trait: Cost 2 (effect text)
//!            (b) Yellow Lv.3: Cost 2 (the printed cost-area line. An earlier pass
//!                dropped it, believing the crawler had garbled the cost to 0; nothing was
//!                garbled — a promo printing was overwriting this card's base row).
//! Effect: [Special Digivolution Condition] [Digivolve] Lv.3 w/[ADVENTURE] trait: Cost 2
//!         [Security] At the end of the battle, play this card without paying the cost.
//!         [On Play] [When Digivolving] Give 2 of your opponent's Digimon ＜Security A. -1＞ until
//!         their turn ends. (This Digimon checks 1 fewer security card.)
//! Inherited: [When Attacking] [Once Per Turn] 1 of your opponent's Digimon gets -2000 DP for the
//!            turn.
//! Security: (none)
//!
//! - `[Security]` = the O3 end-of-battle play (`Op::PlayThisSecurityCardEndOfBattle`, ST7-06
//!   pattern): the revealed Gatomon first fights its §13-1-8-3 Security-Digimon battle, then is
//!   played for free — firing its `[On Play]`.
//! - effect `[On Play]`+`[When Digivolving]` (one body, two self-triggers): a mandatory "Give 2"
//!   — pick exactly min(2, candidates) opponent Digimon (§15-10-2-1 do-what-you-can; none ⇒ skip)
//!   and grant `Kw::SecurityAttack(-1)`. "Until their turn ends" can resolve on EITHER player's
//!   turn (security / a future Blast timing) → `until_their_turn_end(ctx)` reads the live turn,
//!   never a hardcoded one.
//! - inherited `[When Attacking][Once Per Turn]`: a mandatory 1-target -2000 DP for the turn
//!   (empty board ⇒ skip).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st20_05::DEBUFF_TARGET;
use crate::decision::prompt::catalog::st20_05::SEC_MINUS_TARGETS;

// [Security] At the end of the battle, play this card without paying the cost.
fn security_play_at_end_of_battle(_ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCardEndOfBattle]))
}

// [On Play] [When Digivolving] Give 2 of your opponent's Digimon ＜Security A. -1＞ until their
// turn ends.
fn give_two_sec_minus_one(ctx: &Ctx) -> RunResult {
    // Mandatory "Give 2": exactly 2 when available, fewer when fewer exist (auto-clamped).
    let targets = ctx.pick_digimons_prompt(Filter::opponent_digimon(), 2, 2, &SEC_MINUS_TARGETS)?;
    if targets.is_empty() {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GrantKeyword {
        targets,
        keyword: Kw::SecurityAttack(-1),
        duration: until_their_turn_end(ctx),
    }]))
}

// Inherited [When Attacking] [Once Per Turn] 1 of your opponent's Digimon gets -2000 DP.
fn inherited_when_attacking(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_TARGET)? {
            Some(iid) => Outcome::Sequence(vec![Op::ModifyDp {
                iid,
                delta: -2000,
                duration: Duration::ThisTurn,
            }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "ST20-05",
    name: "テイルモン",
    card_type: CardType::Digimon,
    form: Form::Champion,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        DigivolveReq {
            colors: &[],
            level: Some(3),
            cost: 2,
            traits: &["アドベンチャー"],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        // The printed cost-area line, once dropped as "the crawler garbled the cost to 0".
        // Nothing was garbled: a promo printing was overwriting this card's base row.
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 2,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    traits: &[crate::TypeTrait::HOLY_BEAST, crate::TypeTrait::ADVENTURE],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[3],
            section: EffectSection::Inherited,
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
            id: "main-3",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] Give 2 of your opponent's Digimon ＜Security A. -1＞ until their turn ends. (This Digimon checks 1 fewer security card.)",
                "【登場時】【進化時】相手のターン終了まで、相手のデジモン2体に≪Sアタック-1≫（このデジモンがチェックする枚数-1）を与える。",
                "【登場時】【進化時】在對方回合結束前，造成對方2隻數碼寶貝《S攻擊-1》（此數碼寶貝進行確認的張數-1）。",
                "【登场时】【进化时】直到对方的回合结束为止，给与对方的2只数码宝贝《安防攻击-1》（此数码宝贝判定的张数-1）效果。",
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
                run: |ctx| security_play_at_end_of_battle(ctx),
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| give_two_sec_minus_one(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| give_two_sec_minus_one(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_when_attacking(ctx),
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
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static LOW: CardDef = CardDef {
        number: "T-LOW",
        name: "Lowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // An [ADVENTURE] Lv.3 source for the printed trait digivolve line.
    static ADV_RK: CardDef = CardDef {
        number: "T-ARK",
        name: "Advrookie",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::ADVENTURE],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // O3 discriminator (ST7-06 pattern): the revealed Gatomon FIGHTS its security battle first
    // (4000 deletes the 3000 attacker), is THEN played for free, and its [On Play] gives 2 of
    // the checker's surviving Digimon ＜Security A. -1＞ (fired on the OPPONENT's turn → the
    // grant lands as ThisTurn via `until_their_turn_end`).
    #[test]
    fn security_battle_then_play_then_on_play_debuffs_two() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 10;
        g.players[0].battle = vec![
            inst(1, &["T-FOE"]), // attacker (3000 — loses to Gatomon's 4000)
            inst(2, &["T-FOE"]),
            inst(3, &["T-FOE"]),
        ];
        g.players[1].security = vec!["ST20-05".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                // Gatomon's [On Play]: give the 2 surviving p0 Digimon ＜Security A. -1＞.
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2, 3])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the attacker lost the §13-1-8-3 security battle — proving the battle ran first"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("ST20-05")),
            "Gatomon was played to its owner's field at the end of the battle"
        );
        assert!(c.players[1].security.is_empty());
        assert!(!c.players[1].trash.iter().any(|t| t == "ST20-05"));
        for iid in [2, 3] {
            assert!(
                crate::has_keyword(c, &reg, iid, Property::SecurityAttack(-1)),
                "both chosen Digimon got ＜Security A. -1＞"
            );
        }
    }

    // "Give 2" with only 1 opponent Digimon gives 1 (do-what-you-can); fired on YOUR turn the
    // grant must survive into the opponent's turn ("until THEIR turn ends" = UntilNextTurn here).
    #[test]
    fn on_play_clamps_to_one_target_and_lasts_through_their_turn() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 10;
        g.players[0].hand = vec!["ST20-05".into()];
        g.players[0].deck = vec!["T-FOE".into(), "T-FOE".into()];
        g.players[1].battle = vec![inst(9, &["T-FOE"])];
        g.players[1].deck = vec!["T-FOE".into(), "T-FOE".into()]; // for p1's turn-start draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![9])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            crate::has_keyword(e.committed(), &reg, 9, Property::SecurityAttack(-1)),
            "the lone opponent Digimon got the grant"
        );
        // End p0's turn: "until their turn ends" must keep the grant alive on p1's turn.
        let mut r = e.act(Action::Pass);
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert_eq!(c.turn, 1, "the turn passed to the opponent");
        assert!(
            crate::has_keyword(c, &reg, 9, Property::SecurityAttack(-1)),
            "the grant survives into the opponent's turn (their turn hasn't ended yet)"
        );
    }

    // [When Digivolving] fires the same body, via the printed trait line (Lv.3 w/[ADVENTURE]:
    // cost 2 — the 勘誤 line).
    #[test]
    fn when_digivolving_gives_two_sec_minus_one() {
        let reg = Registry::new(vec![&CARD, &FOE, &ADV_RK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle = vec![inst(1, &["T-ARK"])];
        g.players[0].hand = vec!["ST20-05".into()];
        g.players[0].deck = vec!["T-FOE".into()]; // §8-1-3 draw
        g.players[1].battle = vec![inst(11, &["T-FOE"]), inst(12, &["T-FOE"])];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(r, StepResult::AwaitDecision);
        assert_eq!(
            e.decision().unwrap().prompt.intent,
            PickIntent::DigivolveCost
        );
        assert!(matches!(&e.decision().unwrap().kind,
            DecisionKind::ChooseMode { labels, .. }
                if labels.len() == 2 && labels[0].en.contains("[ADVENTURE]")));
        r = e.answer_choice(Answer::Number(0)); // Choose the printed ADVENTURE condition.
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![11, 12])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        let stack = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("the stack");
        assert_eq!(stack.stack_top().map(String::as_str), Some("ST20-05"));
        assert_eq!(c.memory, 3, "the printed trait line cost 2 was paid");
        for iid in [11, 12] {
            assert!(
                crate::has_keyword(c, &reg, iid, Property::SecurityAttack(-1)),
                "both opponent Digimon got ＜Security A. -1＞"
            );
        }
    }

    // Inherited [When Attacking][Once Per Turn]: the host attacks, 1 chosen opponent Digimon
    // gets -2000 DP for the turn.
    #[test]
    fn inherited_when_attacking_debuffs_one_opponent_digimon() {
        let reg = Registry::new(vec![&CARD, &FOE, &LOW]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 30;
        g.players[0].battle = vec![inst(1, &["ST20-05", "T-FOE"])]; // host top 3000
        g.players[1].battle = vec![inst(20, &["T-FOE"])]; // 3000, the debuff target
        g.players[1].security = vec!["T-LOW".into()]; // 1000 — the attacker survives the check
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![20])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 20),
            1000,
            "3000 - 2000 from the inherited [When Attacking]"
        );
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the attacker survived its security battle (3000 vs 1000)"
        );
    }

    // No opponent Digimon ⇒ the inherited pick auto-skips (no decision beyond the attack flow).
    #[test]
    fn inherited_when_attacking_skips_on_empty_board() {
        let reg = Registry::new(vec![&CARD, &FOE, &LOW]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 30;
        g.players[0].battle = vec![inst(1, &["ST20-05", "T-FOE"])];
        g.players[1].security = vec!["T-LOW".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut digimon_picks = 0;
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => {
                    digimon_picks += 1;
                    e.answer_choice(Answer::Iids(vec![]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(
            digimon_picks, 0,
            "no target ⇒ the inherited debuff never prompts"
        );
        assert!(
            e.committed().players[1].security.is_empty(),
            "the attack still checked security"
        );
    }
}
