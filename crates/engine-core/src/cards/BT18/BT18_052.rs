//! BT18-052 CannonBeemon（キャノンビーモン） — Digimon / Green·Black / Lv.5 / DP 8000 / play cost 8 / Ultimate / Virus /
//!   [Cyborg][X Antibody][Royal Base].
//! Digivolve: Green·Black Lv.4: Cost 4.
//! Effect: [Special Digivolution Condition] [Digivolve] Lv.4 w/[Royal Base] trait: Cost 3
//!         {Security} [Opponent's Turn] All of your [Royal Base] trait Digimon gain ＜Blocker＞.
//!         [On Play] [When Digivolving] For each of your face-up security cards, ＜De-Digivolve 1＞ 1 of
//!           your opponent's Digimon.
//!         (Rule) Trait: Has [Insectoid] Type.
//! Inherited: [All Turns] [Once Per Turn] When this Digimon deletes your opponent's Digimon in battle,
//!            trash their top security card.
//! Security: (none)
//! Q&A: Q2982 (perform per face-up-security count) — no published text; the count drives the number of
//!   ＜De-Digivolve 1＞ resolutions.
//!
//! Q&A references: Q3521, Q3522.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt18_052::DEDIGIVOLVE_PICK;

/// "All of your [Royal Base] trait Digimon" — a friendly field Digimon with the [Royal Base] trait.
fn field_royal_base(d: &FieldCard<'_>) -> bool {
    d.is_digimon() && crate::card_query::catalog::bt18_052::TRAIT_EXACT_1.matches(&d)
}

/// `[On Play]`/`[When Digivolving]`: for each of the controller's FACE-UP security cards, one round
/// of "choose 1 opponent Digimon, ＜De-Digivolve 1＞ it" — resolved one at a time so the next round
/// chooses on the board the previous peel left (Q2982).
fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    let faceup = ctx.game.security_face_up(ctx.controller).count();
    repeat_de_digivolve_1(ctx, faceup, &DEDIGIVOLVE_PICK)
}

/// inherited `[All Turns][Once Per Turn]` (`When::WhenWinningBattle`): when the carrier deletes an
/// opponent Digimon in battle, trash their top security card.
fn inherited_battle_win_trash_sec(ctx: &Ctx) -> RunResult {
    let opp = 1 - ctx.controller;
    Ok(Outcome::Sequence(vec![Op::TrashSecurityTop {
        player: opp,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT18-052",
    name: "キャノンビーモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Black],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[
        // Printed Green·Black Lv.4 cost-4 = TWO single-colour OR lines (§4-24).
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] Lv.4 w/[Royal Base] trait: Cost 3.
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["ローヤルベース"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::CYBORG,
        crate::TypeTrait::X_ANTIBODY,
        crate::TypeTrait::ROYAL_BASE,
    ],
    rule_traits: &["昆虫型"],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When this Digimon deletes your opponent's Digimon in battle, trash their top security card.",
                "【お互いのターン】[ターンに1回]このデジモンがバトルで相手のデジモンを消滅させたとき、相手のセキュリティを上から1枚破棄する。",
                "【雙方回合】［每回合1次］此數碼寶貝在對戰中消滅對方的數碼寶貝時，從對方安全區最上面廢除1張卡片。",
                "【双方的回合】[每回合1次]当此数码宝贝通过战斗消灭对方的数码宝贝时，丢弃对方安防区最上方的1张卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] For each of your face-up security cards, ＜De-Digivolve 1＞ 1 of your opponent's Digimon.",
                "【登場時】【進化時】相手のデジモン1体を自分の表向きのセキュリティ1枚ごとに、≪退化1≫。",
                "【登場時】【進化時】我方安全區每有1張正面朝上的卡片，將對方1隻數碼寶貝《退化1》。",
                "【登场时】【进化时】我方每持有1张正面朝上的安防卡牌，将对方的1只数码宝贝《退化1》。",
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
        Effect::new(
            When::WhenWinningBattle,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_battle_win_trash_sec(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        // {Security} [Opponent's Turn]: while FACE UP in security, the owner's [Royal Base] field
        // Digimon gain ＜Blocker＞.
        active_at: ActiveAt::Security,
        scope: Scope::YourMatching(field_royal_base),
        turn: TurnScope::OpponentTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Blocker)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static RB_DIGIMON: CardDef = CardDef {
        number: "T-RB",
        name: "RoyalBasemon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::ROYAL_BASE],
        ..CardDef::EMPTY
    };
    static LV4_SRC: CardDef = CardDef {
        number: "T-SRC",
        name: "Srcmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::ROYAL_BASE],
        ..CardDef::EMPTY
    };
    static OPP_TOP: CardDef = CardDef {
        number: "T-OT",
        name: "OppTopmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static OPP_UNDER: CardDef = CardDef {
        number: "T-OU",
        name: "OppUndermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving]: with 2 face-up security cards, ＜De-Digivolve 1＞ twice on an opponent Digimon
    // (its 2 under-cards are trashed).
    #[test]
    fn de_digivolves_per_face_up_security() {
        use crate::SecCard;
        let reg = Registry::new(vec![&CARD, &LV4_SRC, &OPP_TOP, &OPP_UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SRC"])); // the digivolving source (→ CannonBeemon)
        g.players[0].hand = vec!["BT18-052".into()];
        g.players[0].deck = vec!["T-SRC".into()];
        // 2 face-up security cards → 2 De-Digivolve resolutions.
        g.players[0].security = vec![
            SecCard {
                card: "T-SRC".into(),
                faceup: true,
            },
            SecCard {
                card: "T-SRC".into(),
                faceup: true,
            },
        ];
        // Opponent Digimon with 2 under-cards (so De-Digivolve x2 strips both).
        g.players[1]
            .battle
            .push(inst(20, &["T-OU", "T-OU", "T-OT"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                // The digivolve cost choice (Green Lv.4 cost-4 vs [Royal Base] cost-3) — pick cheapest.
                DecisionKind::ChooseMode { labels, .. } => {
                    let pick = labels.iter().position(|l| l.en == "3").unwrap_or(0);
                    e.answer_choice(Answer::Number(pick as i32))
                }
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&20) => {
                    e.answer_choice(Answer::Iids(vec![20]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 20)
            .expect("opp");
        // ＜De-Digivolve 1＞ ×2 trashes the TOP twice (§16-12: T-OT(Lv5) then T-OU(Lv4), both > Lv.3),
        // leaving the bottom T-OU.
        assert_eq!(
            opp.stack(),
            vec!["T-OU".to_string()],
            "2 face-up security → De-Digivolve x2 stripped the top two cards"
        );
    }

    // Q2982: the two ＜De-Digivolve 1＞ are separate resolutions processed one at a time, so the
    // SECOND round chooses on the board the first peel left — a Digimon stripped to zero
    // digivolution cards by round 1 is marked "nothing to peel" in round 2's window.
    #[test]
    fn the_second_round_reads_the_board_the_first_one_left() {
        use crate::SecCard;
        let reg = Registry::new(vec![&CARD, &LV4_SRC, &OPP_TOP, &OPP_UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SRC"]));
        g.players[0].hand = vec!["BT18-052".into()];
        g.players[0].deck = vec!["T-SRC".into()];
        g.players[0].security = vec![
            SecCard {
                card: "T-SRC".into(),
                faceup: true,
            },
            SecCard {
                card: "T-SRC".into(),
                faceup: true,
            },
        ];
        // iid 20 holds exactly 1 digivolution card; iid 21 holds 2.
        g.players[1].battle.push(inst(20, &["T-OU", "T-OT"]));
        g.players[1]
            .battle
            .push(inst(21, &["T-OU", "T-OU", "T-OT"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut round = 0;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseMode { labels, .. } => {
                    let pick = labels.iter().position(|l| l.en == "3").unwrap_or(0);
                    e.answer_choice(Answer::Number(pick as i32))
                }
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&20) => {
                    round += 1;
                    let ix = options.iter().position(|&o| o == 20).expect("20 offered");
                    //  per-option marker is computed from a dry run of THIS window, so
                    // it reports the board the window was raised on.
                    let empty = e.probe_choice_warnings().iter().any(|w| {
                        w.option == Some(ix)
                            && w.kind == WarningKind::NoEffect(NoEffectReason::NothingToPeel)
                    });
                    if round == 1 {
                        assert!(!empty, "round 1: iid 20 still holds a digivolution card");
                        e.answer_choice(Answer::Iids(vec![20]))
                    } else {
                        assert!(
                            empty,
                            "round 2 reads the post-peel board: iid 20 has nothing left to peel"
                        );
                        e.answer_choice(Answer::Iids(vec![21]))
                    }
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(round, 2, "2 face-up security cards = 2 rounds");
        let c = e.committed();
        let find = |iid: crate::Iid| {
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == iid)
                .map(|i| i.stack().len())
                .unwrap_or(0)
        };
        assert_eq!(find(20), 1, "iid 20 lost its only digivolution card");
        assert_eq!(find(21), 2, "iid 21 lost one of its two");
    }

    // effect[0] [On Play]: same body, driven via a direct play from hand.
    #[test]
    fn on_play_de_digivolves_per_face_up_security() {
        use crate::SecCard;
        let reg = Registry::new(vec![&CARD, &OPP_TOP, &OPP_UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT18-052".into()];
        g.players[0].security = vec![
            SecCard {
                card: "T-SRC".into(),
                faceup: true,
            },
            SecCard {
                card: "T-SRC".into(),
                faceup: true,
            },
        ];
        g.players[1]
            .battle
            .push(inst(20, &["T-OU", "T-OU", "T-OT"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&20) => {
                    e.answer_choice(Answer::Iids(vec![20]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 20)
            .expect("opp");
        assert_eq!(
            opp.stack(),
            vec!["T-OU".to_string()],
            "2 face-up security → De-Digivolve x2 from [On Play]"
        );
    }

    // No face-up security cards → the box does nothing.
    #[test]
    fn no_de_digivolve_without_face_up_security() {
        let reg = Registry::new(vec![&CARD, &LV4_SRC, &OPP_TOP, &OPP_UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SRC"]));
        g.players[0].hand = vec!["BT18-052".into()];
        g.players[0].deck = vec!["T-SRC".into()];
        g.players[0].security = vec!["T-SRC".into()]; // a FACE-DOWN security card (default)
        g.players[1].battle.push(inst(20, &["T-OU", "T-OT"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        // The only decision is the digivolve cost choice — with NO face-up security the ＜De-Digivolve＞
        // box offers no target pick at all.
        let mut dedigivolve_offered = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMode { labels, .. } => {
                    let pick = labels.iter().position(|l| l.en == "3").unwrap_or(0);
                    e.answer_choice(Answer::Number(pick as i32))
                }
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&20) => {
                    dedigivolve_offered = true;
                    e.answer_choice(Answer::Iids(vec![20]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            !dedigivolve_offered,
            "no face-up security → the ＜De-Digivolve＞ box offered no target"
        );
        let c = e.committed();
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 20)
            .expect("opp");
        assert_eq!(opp.stack().len(), 2, "opponent's under-card untouched");
    }

    // {Security} [Opponent's Turn]: while CannonBeemon is FACE UP in security on the OPPONENT's turn,
    // the owner's [Royal Base] field Digimon gain ＜Blocker＞.
    #[test]
    fn security_grants_blocker_on_opponent_turn() {
        use crate::SecCard;
        let reg = Registry::new(vec![&CARD, &RB_DIGIMON]);
        let mut g = Game::new();
        g.turn = 1; // the OPPONENT's turn
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-RB"]));
        g.players[0].security = vec![SecCard {
            card: "BT18-052".into(),
            faceup: true,
        }];
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::Blocker,
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "[Royal Base] Digimon gains ＜Blocker＞ on the opponent's turn"
        );
        // On the controller's own turn, the [Opponent's Turn] gate is off.
        g.turn = 0;
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "no ＜Blocker＞ on the controller's own turn"
        );
    }

    // Inherited [All Turns][OPT]: deleting an opponent Digimon in battle trashes their top security.
    #[test]
    fn inherited_battle_win_trashes_opp_top_security() {
        use crate::SecCard;
        static CARRIER: CardDef = CardDef {
            number: "T-CAR",
            name: "Carriermon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(6),
            dp: CardNumber::new(12000),
            play_cost: CardNumber::new(12),
            ..CardDef::EMPTY
        };
        static WEAK: CardDef = CardDef {
            number: "T-WK",
            name: "Weakmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &CARRIER, &WEAK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT18-052", "T-CAR"])); // CannonBeemon buried
        let mut foe = inst(10, &["T-WK"]);
        foe.suspended = true;
        g.players[1].battle.push(foe);
        g.players[1].security = vec![
            SecCard {
                card: "T-WK".into(),
                faceup: false,
            },
            SecCard {
                card: "T-WK".into(),
                faceup: false,
            },
        ];
        let sec_before = g.players[1].security.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "foe deleted in battle"
        );
        assert_eq!(
            c.players[1].security.len(),
            sec_before - 1,
            "opponent's top security trashed on the battle win"
        );
    }
}
