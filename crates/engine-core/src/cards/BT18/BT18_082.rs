//! BT18-082 Lucemon: Chaos Mode（ルーチェモン：フォールダウンモード） — Digimon / Purple·Yellow / Lv.5 / DP 13000 / play cost 13 / Ultimate /
//!   Virus / [Demon Lord][Seven Great Demon Lords].
//! Digivolve: Purple·Yellow Lv.4: Cost 8. (Also the named [Lucemon] line below.)
//! Effect: [Special Digivolution Condition] [Digivolve] [Lucemon]: Cost 6
//!         [On Play] [When Digivolving] Your opponent may delete 1 of their Digimon or Tamers. If this
//!           effect didn't delete, ＜Recovery +1 ≪Deck≫＞ and trash your opponent's top security card.
//!         [All Turns] [Once Per Turn] When this Digimon would leave the battle area, by trashing your
//!           bottom security card, it doesn't leave.
//! Inherited: (none)
//! Security: (none)
//! Q&A: Q3043 — an effect-immune opponent Digimon isn't affected, so "this effect didn't delete" and
//!      the ＜Recovery＞ + trash-top-sec branch runs.
//!
//! References: §4-24.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt18_082::OPP_DELETE_PICK;
use crate::decision::prompt::catalog::bt18_082::PREVENT_GATE;

/// Every field instance (Digimon OR Tamer) of `player` — the opponent's own delete candidates.
fn own_digimon_or_tamer(ctx: &Ctx, player: Pid) -> Vec<Iid> {
    ctx.game
        .battle(player)
        .filter(|i| {
            top_card_def(ctx.game, ctx.registry, i.iid())
                .is_some_and(|d| d.is_digimon() || d.is_tamer())
        })
        .map(|i| i.iid())
        .collect()
}

fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    let opp = 1 - ctx.controller;
    let cands = own_digimon_or_tamer(ctx, opp);
    // "Your opponent MAY delete 1 of their Digimon or Tamers" — opp-chooser, 0-or-1.
    let chosen = if cands.is_empty() {
        None
    } else {
        ctx.pick_from_iids_for_prompt(opp, cands, 0, 1, &OPP_DELETE_PICK)?
            .into_iter()
            .next()
    };
    let me = ctx.controller;
    // "If this effect didn't delete, ＜Recovery +1 (Deck)＞ and trash your opponent's top security."
    // — declined, no candidate, or the chosen card was not actually deleted (Q3043).
    delete_or_else(ctx, chosen, move |_ctx| {
        Ok(Outcome::Sequence(vec![
            Op::ToSecurityFromDeck { player: me, n: 1 },
            Op::TrashSecurityTop { player: opp, n: 1 },
        ]))
    })
}

/// `[All Turns][OPT]` self-leave prevent: by trashing the bottom security card, this Digimon doesn't
/// leave the battle area.
static LEAVE_PREVENT_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::WouldLeave { iid, .. } = ctx.event.clone() else {
            return false;
        };
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        if iid != me {
            return false; // the leaver must be THIS Digimon
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PREVENT_GATE),
        payment: CostPlan::One(CostPart::TrashOwnSecurityBottom),
        benefit: &EffectStage::Replace(|_, _| Replace::PreventLeave),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT18-082",
    name: "ルーチェモン：フォールダウンモード",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Yellow],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(13),
    digivolve: &[
        // Printed Purple·Yellow Lv.4 cost-8 = TWO single-colour OR lines (§4-24 DC OR-split).
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 8,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 8,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Lucemon]: Cost 6 (Digimon name_exact).
        DigivolveReq {
            cost: 6,
            name_exact: Some("ルーチェモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::DEMON_LORD,
        crate::TypeTrait::SEVEN_GREAT_DEMON_LORDS,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] Your opponent may delete 1 of their Digimon or Tamers. If this effect didn't delete, ＜Recovery +1 ≪Deck≫＞ and trash your opponent's top security card.",
                "【登場時】【進化時】相手は自身のデジモン/テイマー1体を消滅できる。この効果で消滅しなかったなら、≪リカバリー+1《デッキ》≫し、相手のセキュリティを上から1枚破棄する。",
                "【登場時】【進化時】對方可以消滅自身1隻數碼寶貝/馴獸師。若以此效果沒有消滅，《復活+1《卡組》》、從對方安全區最上面廢除1張卡片。",
                "【登场时】【进化时】对方可以消灭其1只数码宝贝/驯兽师。若通过此效果没有消灭，则《恢复+1〈卡组〉》，并丢弃对方安防区最上方的1张卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When this Digimon would leave the battle area, by trashing your bottom security card, it doesn't leave.",
                "【お互いのターン】[ターンに1回]このデジモンがバトルエリアを離れるとき、自分のセキュリティを下から1枚破棄することで、離れない。",
                "【雙方回合】［每回合1次］此數碼寶貝即將離開戰鬥區時，從我方安全區最下面廢除1張卡片，即不會離開。",
                "【双方的回合】[每回合1次]当此数码宝贝将要离开战斗区时，可丢弃我方安防区最下方的1张卡牌，并使此数码宝贝不会离开。",
            ),
        },
    ],
    effects: &[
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
        Effect::staged(
            When::WouldLeave,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &LEAVE_PREVENT_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static LV4: CardDef = CardDef {
        number: "T-L4",
        name: "ルーチェモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP_DGM: CardDef = CardDef {
        number: "T-OD",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static REC: CardDef = CardDef {
        number: "T-REC",
        name: "Recmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static JUNK: CardDef = CardDef {
        number: "T-JUNK",
        name: "ジャンクモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn dual_colour_digivolve_is_or_not_and() {
        assert!(
            CARD.digivolve
                .iter()
                .filter(|r| !r.colors.is_empty())
                .all(|r| r.colors.len() <= 1)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("ルーチェモン") && r.cost == 6)
        );
    }

    // [On Play]: opponent has NO Digimon/Tamer → "didn't delete" → ＜Recovery +1＞ + trash opp top sec.
    #[test]
    fn no_opp_target_recovers_and_trashes_opp_security() {
        let reg = Registry::new(vec![&CARD, &LV4, &REC, &JUNK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 13;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-L4"])); // a Lv.4 source for digivolving into Lucemon: CM
        g.players[0].hand = vec!["BT18-082".into()];
        g.players[0].deck = vec!["T-REC".into(), "T-JUNK".into()]; // §8-1-3 draw + a ＜Recovery＞ card
        // opponent has a security stack but NO Digimon/Tamer.
        g.players[1].security = vec![
            SecCard {
                card: "T-JUNK".into(),
                faceup: false,
            },
            SecCard {
                card: "T-JUNK".into(),
                faceup: false,
            },
        ];
        let my_sec_before = g.players[0].security.len();
        let opp_sec_before = g.players[1].security.len();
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
                // The cost choice: the [Lucemon] cost-6 line and the Purple Lv.4 cost-8 line both
                // apply — pick the cheaper named line (label "6").
                DecisionKind::ChooseMode { labels, .. } => {
                    let pick = labels.iter().position(|l| l.en == "6").unwrap_or(0);
                    e.answer_choice(Answer::Number(pick as i32))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].security.len(),
            my_sec_before + 1,
            "＜Recovery +1＞ added a security card"
        );
        assert_eq!(
            c.players[1].security.len(),
            opp_sec_before - 1,
            "the opponent's top security was trashed"
        );
    }

    // effect[0] [On Play]: same body as [When Digivolving], driven by a direct hand play — opponent has
    // no Digimon/Tamer → "didn't delete" → ＜Recovery +1＞ + trash opp top security.
    #[test]
    fn on_play_no_opp_target_recovers_and_trashes_opp_security() {
        let reg = Registry::new(vec![&CARD, &JUNK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 13;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT18-082".into()];
        g.players[0].deck = vec!["T-JUNK".into()]; // a ＜Recovery＞ card
        g.players[1].security = vec![
            SecCard {
                card: "T-JUNK".into(),
                faceup: false,
            },
            SecCard {
                card: "T-JUNK".into(),
                faceup: false,
            },
        ];
        let my_sec_before = g.players[0].security.len();
        let opp_sec_before = g.players[1].security.len();
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0].security.len(),
            my_sec_before + 1,
            "＜Recovery +1＞ added a security card from [On Play]"
        );
        assert_eq!(
            c.players[1].security.len(),
            opp_sec_before - 1,
            "the opponent's top security was trashed"
        );
    }

    // [On Play]: opponent DELETES one of their Digimon → branch does NOT run.
    #[test]
    fn opponent_deletes_skips_recovery_branch() {
        let reg = Registry::new(vec![&CARD, &LV4, &OPP_DGM, &REC, &JUNK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 13;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-L4"]));
        g.players[0].hand = vec!["BT18-082".into()];
        g.players[0].deck = vec!["T-REC".into(), "T-JUNK".into()];
        g.players[1].battle.push(inst(10, &["T-OD"]));
        g.players[1].security = vec![SecCard {
            card: "T-JUNK".into(),
            faceup: false,
        }];
        let my_sec_before = g.players[0].security.len();
        let opp_sec_before = g.players[1].security.len();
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
                // The digivolve cost choice: pick the cheaper [Lucemon] cost-6 line (label "6").
                DecisionKind::ChooseMode { labels, .. } => {
                    let pick = labels.iter().position(|l| l.en == "6").unwrap_or(0);
                    e.answer_choice(Answer::Number(pick as i32))
                }
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10])) // the opponent deletes their own Digimon
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the opponent deleted their own Digimon"
        );
        assert_eq!(
            c.players[0].security.len(),
            my_sec_before,
            "no ＜Recovery＞ (the effect deleted)"
        );
        assert_eq!(
            c.players[1].security.len(),
            opp_sec_before,
            "the opponent's security untouched"
        );
    }

    // Q3043: the opponent's only Digimon "isn't affected by your opponent's effects" —
    // they may still choose it, nothing is deleted, and "this effect didn't delete" is read from
    // the applied report ⇒ ＜Recovery +1＞ + trash their top security card.
    #[test]
    fn opponent_choosing_an_effect_immune_digimon_still_runs_the_branch() {
        static IMMUNE: CardDef = CardDef {
            number: "T-IMMOD",
            name: "Immuneoppmon",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::DpAndKeyword(|_| {
                    vec![Modifier::Immune(Immunity::OpponentAllEffects)]
                }),
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &IMMUNE, &JUNK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 13;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT18-082".into()];
        g.players[0].deck = vec!["T-JUNK".into()]; // the ＜Recovery＞ card
        g.players[1].battle.push(inst(10, &["T-IMMOD"]));
        g.players[1].security = vec![
            SecCard {
                card: "T-JUNK".into(),
                faceup: false,
            },
            SecCard {
                card: "T-JUNK".into(),
                faceup: false,
            },
        ];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Iids(vec![10])], // the opponent chooses their immune Digimon
        );
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "chosen but not deleted"
        );
        assert_eq!(c.players[0].security.len(), 1, "＜Recovery +1＞ ran");
        assert_eq!(
            c.players[1].security.len(),
            1,
            "the opponent's top security card was trashed"
        );
    }

    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(7),
        dp: CardNumber::new(20000),
        play_cost: CardNumber::new(20),
        ..CardDef::EMPTY
    };

    // [All Turns][OPT]: when Lucemon: CM would leave (losing a battle), trash bottom sec → it stays.
    #[test]
    fn leave_prevent_by_trashing_bottom_security() {
        let reg = Registry::new(vec![&CARD, &JUNK, &BIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT18-082"])); // 13000 DP attacker
        g.players[0].security = vec![
            SecCard {
                card: "T-JUNK".into(),
                faceup: false,
            }, // index 0 = bottom (trashed as cost)
            SecCard {
                card: "T-JUNK".into(),
                faceup: false,
            },
        ];
        let mut wall = inst(10, &["T-BIG"]); // 20000 DP → our attacker would die in battle
        wall.suspended = true; // §11-2-7: a Digimon can only be attacked while suspended
        g.players[1].battle.push(wall);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // pay the prevent cost
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "Lucemon: Chaos Mode did NOT leave (the prevent paid its bottom-security cost)"
        );
        assert_eq!(
            c.players[0].security.len(),
            1,
            "the bottom security card was trashed as the cost"
        );
    }
}
