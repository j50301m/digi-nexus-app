//! EX4-074 ShineGreymon: Ruin Mode（シャイングレイモン：ルインモード） — Digimon / Purple·Yellow / Lv.7 / DP 15000 / play 14 / Mega /
//!   Vaccine / [Light Dragon].
//! Digivolve: Purple/Yellow Lv.6: Cost 5. [Special Digivolution Condition] [Digivolve] 4 from
//!   [ShineGreymon].
//! [Effect]
//!   [When Digivolving][On Deletion] Until the end of your opponent's next turn, all of your
//!     opponent's Digimon get -5000DP.
//!   [End of Attack] Delete this Digimon and 1 of your opponent's Digimon, and ＜Recovery +1 (Deck)＞.
//!     Then, if you have a Tamer in play, hatch 1 Digi-Egg card to an empty space in your breeding
//!     area.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q3523 — a Digimon played with ≤5000 DP while this -5000 aura is up is deleted (DP→0) before
//!   its [On Play] can activate — i.e. the aura covers opponent Digimon that ENTER during the window.
//!   Q3524 — the [End of Attack] MUST be activated whenever possible. Q3525 — it also activates when
//!   the opponent has no Digimon.
//!
//! References: §4-24.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex4_074::DELETE_PICK;

fn is_tamer(d: &FieldCard<'_>) -> bool {
    d.is_tamer()
}

/// `[When Digivolving]`/`[On Deletion]`: all opponent Digimon get -5000 DP until the end of the
/// opponent's next turn (a timed aura — covers later entrants, Q3523).
fn minus_5000_aura(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::AddTimedAura {
        suspended: None,
        recipient: None,
        controller: ctx.controller,
        dp: -5000,
        keyword: None,
        requires_keyword: None,
        attack_unsuspended_scope: None,
        restriction: None,
        max_digivolution_cards: None,
        min_level: None,
        max_level: None,
        required_trait: None,
        effect: None,
        side: AuraSide::Opponent,
        duration: Duration::UntilEndOfOpponentsNextTurn,
        immunity: None,
    }]))
}

fn end_of_attack(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let mut ops = vec![Op::Delete { iid: me }];
    // "and 1 of your opponent's Digimon" (skipped when there are none, Q3525).
    if let Some(opp) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DELETE_PICK)? {
        ops.push(Op::Delete { iid: opp });
    }
    // "＜Recovery +1 (Deck)＞".
    ops.push(Op::ToSecurityFromDeck {
        player: ctx.controller,
        n: 1,
    });
    Ok(Outcome::then_sequence(ops, |ctx, _| {
        if controls_field_card(ctx.game, ctx.registry, ctx.controller, is_tamer) {
            Ok(Outcome::Sequence(vec![Op::HatchDigiEgg {
                player: ctx.controller,
            }]))
        } else {
            Ok(Outcome::Nothing)
        }
    }))
}

pub static CARD: CardDef = CardDef {
    number: "EX4-074",
    name: "シャイングレイモン：ルインモード",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(7),
    dp: CardNumber::new(15000),
    play_cost: CardNumber::new(14),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(6),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(6),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        // [Special] [Digivolve] 4 from [ShineGreymon] (name line, alias-aware).
        DigivolveReq {
            cost: 4,
            name_exact: Some("シャイングレイモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::LIGHT_DRAGON],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving][On Deletion]",
                "【進化時】【消滅時】",
                "【進化時】【消滅時】",
                "【进化时】【消灭时】",
            )),
            text: PromptText::new(
                "[When Digivolving][On Deletion] Until the end of your opponent's next turn, all of your opponent's Digimon get -5000DP.",
                "【進化時】【消滅時】次の相手のターン終了まで、相手のデジモン全てをDP-5000。",
                "【進化時】【消滅時】在下一個對方回合結束前，對方全體數碼寶貝的DP值-5000。",
                "【进化时】【消灭时】直到下个对方的回合结束为止，对方所有数码宝贝的DP-5000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Attack]",
                "【アタック終了時】",
                "【攻擊結束時】",
                "【攻击结束时】",
            )),
            text: PromptText::new(
                "[End of Attack] Delete this Digimon and 1 of your opponent's Digimon, and ＜Recovery +1 (Deck)＞. Then, if you have a Tamer in play, hatch 1 Digi-Egg card to an empty space in your breeding area.",
                "【アタック終了時】このデジモンと相手のデジモン1体を消滅させ、≪リカバリー+1《デッキ》≫。その後、自分のテイマーがいるなら、空いている自分の育成エリアにデジタマカード1枚を孵化させる。",
                "【攻擊結束時】消滅此數碼寶貝和對方1隻數碼寶貝，《復活+1《卡組》》。之後，若場上存在我方馴獸師，在我方育成區空位孵化1張數碼蛋卡。",
                "【攻击结束时】消灭此数码宝贝和对方的1只数码宝贝，《恢复+1〈卡组〉》。此后，若我方的场上存在驯兽师，则在我方空闲的养成区中孵化1张数码蛋卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| minus_5000_aura(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| minus_5000_aura(ctx),
            },
        ),
        Effect::new(
            When::EndOfAttack,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| end_of_attack(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SHINE6: CardDef = CardDef {
        number: "T-SHINE",
        name: "シャイングレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static OPP6K: CardDef = CardDef {
        number: "T-O6K",
        name: "Opp6kmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPPBIG: CardDef = CardDef {
        number: "T-OBIG",
        name: "OppBigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TAM",
        name: "Tamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static EGG: CardDef = CardDef {
        number: "T-EGG",
        name: "Eggmon",
        card_type: CardType::DigiEgg,
        colors: &[Color::Yellow],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [When Digivolving]: digivolve from [ShineGreymon] → all opponent Digimon get -5000 DP (a
    // board-wide timed aura).
    #[test]
    fn when_digivolving_minus_5000_board_wide() {
        let reg = Registry::new(vec![&CARD, &SHINE6, &OPP6K, &OPPBIG, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SHINE"], false)); // the [ShineGreymon] source (cost 4)
        g.players[0].hand = vec!["EX4-074".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-O6K"], false)); // 6000 → 1000
        g.players[1].battle.push(inst(11, &["T-OBIG"], false)); // 12000 → 7000
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                // The [ShineGreymon] Yellow Lv.6 source matches both the cost-5 colour and cost-4
                // special line → pick one.
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert_eq!(crate::effective_dp(c, &reg, 10), 1000, "6000 − 5000 = 1000");
        assert_eq!(
            crate::effective_dp(c, &reg, 11),
            7000,
            "12000 − 5000 = 7000 (board-wide)"
        );
    }

    // [End of Attack]: delete self + 1 opponent Digimon, Recovery +1, and (with a Tamer) hatch an egg.
    #[test]
    fn end_of_attack_deletes_self_and_opp_recovers_and_hatches() {
        let reg = Registry::new(vec![&CARD, &SHINE6, &OPPBIG, &TAMER, &EGG, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 30;
        let mut atk = inst(1, &["EX4-074"], false);
        atk.entered_turn = 1;
        g.players[0].battle.push(atk);
        g.players[0].battle.push(inst(2, &["T-TAM"], false)); // a Tamer → hatch enabled
        g.players[0].deck = vec!["T-FILL".into(); 2]; // ＜Recovery +1＞
        g.players[0].egg_deck = vec!["T-EGG".into()]; // an egg to hatch
        g.players[1].battle.push(inst(10, &["T-OBIG"], false)); // the opp delete target
        g.players[1].security = vec![SecCard::down("T-FILL".into())];
        let sec_before = g.players[0].security.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "ShineGreymon: Ruin Mode deleted itself"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "1 opponent Digimon deleted"
        );
        assert_eq!(
            c.players[0].security.len(),
            sec_before + 1,
            "＜Recovery +1 (Deck)＞"
        );
        assert!(
            c.players[0]
                .breeding
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-EGG")),
            "a Digi-Egg was hatched to the breeding area"
        );
    }
}
