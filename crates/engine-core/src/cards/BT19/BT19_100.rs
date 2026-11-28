//! BT19-100 D-Reaper Zone（デ・リーパー=ゾーン） — Option / White / use cost 3 / [D-Reaper].
//! [Effect]
//!   [Security] [Opponent's Turn] When one of your opponent's Digimon attacks, if all of your Digimon
//!   and Tamers have the [D-Reaper] trait, for each digivolution card of 1 of your [Mother D-Reaper]s,
//!   the attacking Digimon gets -1000 DP for the turn.
//!   [Main] If you have no face-up security cards, by trashing your top security card, place this card
//!   face up as your top security card.
//! [Inherited] (none)
//! [Security] [Security] From your hand and without paying the cost, you may play 1 [D-Reaper] trait
//!   card with as high or lower a play cost as the number of 1 of your [Mother D-Reaper]s'
//!   digivolution cards.
//! Q&A: Q3176/Q3177/Q3178 — the face-up security attack effect needs ALL your battle-area Digimon and Tamers to have
//!   [D-Reaper] (breeding-area cards don't count) and at least 1 such card in the battle area. Q3179 —
//!   the [Main] needs you to have NO face-up security cards. Q3180-Q3184 — face-up security mechanics.
//!
//! The face-up security attack trigger debuffs only the attacker for the turn (Q3181).
//! It uses the normal pending queue; selecting one Mother is the controller's choice.

use crate::card_query::catalog::bt19_100 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt19_100::MAIN_GATE;
use crate::decision::prompt::catalog::bt19_100::PLAY_GATE;
use crate::decision::prompt::catalog::bt19_100::PLAY_PICK;

fn is_d_reaper_trait(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::bt19_100::TRAIT_EXACT_1.matches(&d)
}

/// "all of your Digimon and Tamers have the [D-Reaper] trait" — every battle-area
/// instance whose top is a field Digimon OR a Tamer must carry the trait (a placed Option is neither,
/// so it is ignored). Vacuously true with no Digimon/Tamers (Q3177: only the battle area matters).
fn all_field_d_reaper<'g>(
    game: Board<'g>,
    registry: impl RegistryRead<'g>,
    controller: Pid,
) -> bool {
    let registry = registry.read_registry();

    game.battle(controller)
        .all(|i| match top_card_def(game, registry, i.iid()) {
            Some(d) if d.is_digimon() || d.is_tamer() => is_d_reaper_trait(&d),
            _ => true,
        })
}

/// Largest eligible Mother count for the hand-card candidate list.
fn mother_dreaper_max_under<'g>(
    game: Board<'g>,
    registry: impl RegistryRead<'g>,
    controller: Pid,
) -> Option<i32> {
    let registry = registry.read_registry();

    game.battle(controller)
        .filter_map(|i| {
            let is_mother = top_card_def(game, registry, i.iid())
                .is_some_and(|d| d.matches_name(&query::PRINTED_1));
            is_mother.then(|| i.digivolution_len() as i32)
        })
        .max()
}

use crate::decision::prompt::catalog::bt19_100::MOTHER_PICK;

fn attack_condition(ctx: &Ctx) -> bool {
    ctx.game.turn() != ctx.controller
}

/// One snapshot reduction per attack, retained even if its source later leaves security.
fn attacker_debuff(ctx: &Ctx) -> RunResult {
    if !all_field_d_reaper(ctx.game, ctx.registry, ctx.controller) {
        return Ok(Outcome::Nothing);
    }
    let Event::Attacking { iid: attacker, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    let mothers = ctx
        .game
        .battle(ctx.controller)
        .filter(|i| {
            top_card_def(ctx.game, ctx.registry, i.iid())
                .is_some_and(|d| d.matches_name(&query::PRINTED_1))
        })
        .map(|i| i.iid())
        .collect();
    let Some(mother) = ctx
        .pick_from_iids_prompt(mothers, 1, 1, &MOTHER_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    let count = ctx
        .game
        .instance(&mother)
        .map_or(0, |i| i.digivolution_len() as i32);
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid: attacker,
        delta: -1000 * count,
        duration: Duration::ThisTurn,
    }]))
}

/// On-use `[Main]`: if you have no face-up security, trash your top security card and place THIS card
/// face up as your top security card.
const MAIN_PLACE_FACE_UP_TOP_SECURITY_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.security_face_up(ctx.controller).next().is_some() {
            return false;
        }

        if ctx.game.security_len(ctx.controller) == 0 {
            return false;
        }

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&MAIN_GATE),
        payment: CostPlan::One(CostPart::TrashSecurityTop {
            opponent: false,
            count: 1,
        }),
        benefit: &EffectStage::Process(|_ctx, _| {
            Ok(Outcome::Sequence(vec![Op::PlaceThisCardFaceUpOnSecurity]))
        }),
    }),
};

/// `[Security]`: you may play 1 [D-Reaper] card from hand for free (play cost ≤ a Mother's under count).
fn security_play(ctx: &ActivationCtx) -> RunResult {
    let Some(cap) = mother_dreaper_max_under(ctx.game, ctx.registry, ctx.controller) else {
        return Ok(Outcome::Nothing);
    };
    let cands: Vec<usize> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry
                .get(c)
                .is_some_and(|d| is_d_reaper_trait(&d) && d.is_play_cost_at_most(cap))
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
                ctx.controller,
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
            player: ctx.controller,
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
    number: "BT19-100",
    name: "デ・リーパー=ゾーン",
    card_type: CardType::Option,
    colors: &[Color::White],
    play_cost: CardNumber::new(3),
    traits: &[crate::TypeTrait::D_REAPER],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Security] [Opponent's Turn]",
                "[セキュリティ]【相手のターン】",
                "［安全區］【對方回合】",
                "[安防]【对方的回合】",
            )),
            text: PromptText::new(
                "[Security] [Opponent's Turn] When one of your opponent's Digimon attacks, if all of your Digimon and Tamers have the [D-Reaper] trait, for each digivolution card of 1 of your [Mother D-Reaper]s, the attacking Digimon gets -1000 DP for the turn.",
                "[セキュリティ]【相手のターン】相手のデジモンがアタックしたとき、自分のデジモンとテイマー全てが特徴に「デ・リーパー」を持つなら、ターン終了まで、アタックしたデジモンを自分の「マザー デ・リーパー」1体の進化元1枚ごとに、DP-1000。",
                "［安全區］【對方回合】對方的數碼寶貝攻擊時，若我方的數碼寶貝和馴獸師全體擁有「數碼死神」特徵，在回合結束前，我方1隻「母型數碼死神」每有1張進化元卡，進行攻擊的數碼寶貝DP值-1000。",
                "[安防]【对方的回合】当对方的数码宝贝进行攻击时，若我方的所有数码宝贝和驯兽师拥有“数码死神”特征，则直到回合结束为止，我方的1只“母型数码死神”每持有1张进化源，进行攻击的数码宝贝DP-1000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] If you have no face-up security cards, by trashing your top security card, place this card face up as your top security card.",
                "【メイン】自分の表向きのセキュリティがないなら、自分のセキュリティを上から1枚破棄することで、このカードをセキュリティの上に表向きで置く。",
                "【主要】若我方安全區沒有正面朝上的卡片，從我方安全區最上面廢除1張卡片，將這張卡片正面朝上放置在安全區上面。",
                "【主要】若我方没有正面朝上的安防卡牌，则可丢弃我方安防区最上方的1张卡牌，并将此卡牌正面朝上置于安防区最上方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-box",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] From your hand and without paying the cost, you may play 1 [D-Reaper] trait card with as high or lower a play cost as the number of 1 of your [Mother D-Reaper]s' digivolution cards.",
                "【セキュリティ】自分の手札から、特徴に「デ・リーパー」を持ち、登場コストが自分の「マザー デ・リーパー」1体の進化元の枚数以下のカード1枚をコストを支払わずに登場できる。",
                "【安全區】從我方手牌中，1張擁有「數碼死神」特徵、登場消耗值低於等於我方1隻「母型數碼死神」的進化元卡張數的卡片不需耗費消耗值即可登場。",
                "【安防】可以从我方的手牌中，不支付费用登场1张拥有“数码死神”特征且登场费用不高于我方1只“母型数码死神”进化源张数的卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::staged_option_use(StagedProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            stages: &MAIN_PLACE_FACE_UP_TOP_SECURITY_STAGES,
        }),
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
            When::WhenOpponentAttacks,
            EffectBox {
                turn: TurnScope::OpponentTurn,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtTrigger(attack_condition)),
                run: |ctx| attacker_debuff(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static DREAPER: CardDef = CardDef {
        number: "T-DR",
        name: "ADR-01=ジュリ",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(0),
        traits: &[crate::TypeTrait::D_REAPER],
        ..CardDef::EMPTY
    };
    static MOTHER: CardDef = CardDef {
        number: "T-MO",
        name: "マザー デ・リーパー",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(20),
        traits: &[crate::TypeTrait::D_REAPER],
        ..CardDef::EMPTY
    };
    const OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A non-D-Reaper friendly Digimon (breaks the all-D-Reaper gate).
    static NONDR: CardDef = CardDef {
        number: "T-ND",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn attack_board(face_up: bool) -> Game {
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = -5;
        g.next_iid = 100;
        g.players[0].battle = vec![stack_of(1, &["T-DR", "T-DR", "T-MO"])];
        g.players[0].security = vec![if face_up {
            SecCard::up("BT19-100".into())
        } else {
            SecCard::down("BT19-100".into())
        }];
        g.players[1].battle = vec![stack_of(20, &["T-OPP"]), stack_of(21, &["T-OPP"])];
        for p in &mut g.players {
            p.deck = vec!["T-DR".into(); 10];
        }
        g
    }

    fn finish_attack(e: &mut Engine<'_>) {
        for _ in 0..30 {
            let Some(d) = e.decision() else {
                return;
            };
            let answer = match d.kind.selection_kind() {
                DecisionKind::ChooseDigimon { options, min, .. } => {
                    Answer::Iids(options.iter().take(usize::from(*min)).copied().collect())
                }
                DecisionKind::ChoosePendingEffect { .. } => Answer::Number(0),
                DecisionKind::ChooseCards { min, .. } => {
                    Answer::Indices((0..usize::from(*min)).collect())
                }
                DecisionKind::YesNo | DecisionKind::Confirm => Answer::Bool(false),
                other => panic!("unexpected decision {other:?}"),
            };
            e.answer_choice(answer);
        }
        panic!("attack did not settle");
    }

    #[test]
    fn face_up_security_debuffs_only_attacker_and_survives_source_check_and_restore() {
        let reg = Registry::new(vec![&CARD, &DREAPER, &MOTHER, &OPP]);
        let g = attack_board(true);
        assert_eq!(crate::effective_dp(&g, &reg, 20), 5000);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 20,
                target: crate::AttackTargetData::Player
            }),
            StepResult::AwaitDecision
        );
        let continuation =
            serde_json::from_slice(&serde_json::to_vec(&e.snapshot()).unwrap()).unwrap();
        let mut e = Engine::restore(continuation, &reg);
        finish_attack(&mut e);
        assert!(
            e.committed().players[0].security.is_empty(),
            "source was checked"
        );
        assert_eq!(crate::effective_dp(e.committed(), &reg, 20), 3000);
        assert_eq!(crate::effective_dp(e.committed(), &reg, 21), 5000);
        assert!(e.events().iter().any(|e| matches!(e, ClientEvent::EffectActivated { effect_ref: Some(r), .. } if r.card == "BT19-100" && r.id == "main-1")));
    }

    #[test]
    fn hidden_security_and_non_dreaper_board_do_not_debuff() {
        let reg = Registry::new(vec![&CARD, &DREAPER, &MOTHER, &OPP, &NONDR]);
        for mixed in [false, true] {
            let mut g = attack_board(mixed);
            if mixed {
                g.players[0].battle.push(stack_of(3, &["T-ND"]));
            }
            let mut e = Engine::new(g, &reg);
            e.act(Action::Attack {
                attacker: 20,
                target: crate::AttackTargetData::Player,
            });
            finish_attack(&mut e);
            assert_eq!(crate::effective_dp(e.committed(), &reg, 20), 5000);
        }
    }

    #[test]
    fn attacker_at_zero_dies_before_check_and_other_digimon_is_untouched() {
        let reg = Registry::new(vec![&CARD, &DREAPER, &MOTHER, &OPP]);
        let mut g = attack_board(true);
        g.players[0].battle[0] = stack_of(1, &["T-DR", "T-DR", "T-DR", "T-DR", "T-DR", "T-MO"]);
        let mut e = Engine::new(g, &reg);
        e.act(Action::Attack {
            attacker: 20,
            target: crate::AttackTargetData::Player,
        });
        finish_attack(&mut e);
        assert!(!e.committed().players[1].battle.iter().any(|i| i.iid == 20));
        assert_eq!(e.committed().players[0].security.len(), 1);
        assert_eq!(crate::effective_dp(e.committed(), &reg, 21), 5000);
    }

    #[test]
    fn controller_chooses_mother_and_each_attack_stacks_until_turn_end() {
        let reg = Registry::new(vec![&CARD, &DREAPER, &MOTHER, &OPP]);
        let mut g = attack_board(true);
        g.players[0].battle.push(stack_of(3, &["T-DR", "T-MO"]));
        // Keep the security source: attack another suspended D-Reaper instead.
        g.players[0]
            .battle
            .push(stack_of(4, &["T-DR"]).with_suspended(true));
        let mut e = Engine::new(g, &reg);
        e.act(Action::Attack {
            attacker: 20,
            target: crate::AttackTargetData::Digimon(4),
        });
        assert!(
            matches!(&e.decision().unwrap().kind, DecisionKind::ChooseDigimon { options, .. } if options == &[1, 3])
        );
        e.answer_choice(Answer::Iids(vec![3]));
        finish_attack(&mut e);
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 20),
            4000,
            "do not auto-select largest Mother"
        );
        let mut g = e.committed().clone();
        g.players[1].battle[0].suspended = false;
        let mut e = Engine::new(g, &reg);
        e.act(Action::Attack {
            attacker: 20,
            target: crate::AttackTargetData::Player,
        });
        e.answer_choice(Answer::Iids(vec![3]));
        finish_attack(&mut e);
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 20),
            3000,
            "one reduction per attack"
        );
        e.act(Action::Pass);
        finish_attack(&mut e);
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 20),
            5000,
            "expires at turn end"
        );
    }

    #[test]
    fn vortex_and_overclock_attacks_trigger_face_up_security() {
        static VORTEX: CardDef = CardDef {
            properties: &[Property::Vortex],
            ..OPP
        };
        static OVERCLOCK: CardDef = CardDef {
            properties: &[Property::Overclock {
                trait_: "デ・リーパー",
            }],
            ..OPP
        };
        for attacker in [&VORTEX, &OVERCLOCK] {
            let reg = Registry::new(vec![&CARD, &DREAPER, &MOTHER, attacker]);
            let mut g = attack_board(true);
            // Five sources delete the 5000-DP attacker before its battle/check can happen.
            g.players[0].battle[0] = stack_of(1, &["T-DR", "T-DR", "T-DR", "T-DR", "T-DR", "T-MO"]);
            g.players[0]
                .battle
                .push(stack_of(3, &["T-DR"]).with_suspended(true));
            g.players[1].battle = vec![stack_of(20, &["T-OPP"]), stack_of(21, &["T-DR"])];
            let mut e = Engine::new(g, &reg);
            e.act(Action::Pass);
            for _ in 0..30 {
                let Some(d) = e.decision() else {
                    break;
                };
                let answer = match d.kind.selection_kind() {
                    DecisionKind::ChooseDigimon { options, .. } => Answer::Iids(vec![options[0]]),
                    DecisionKind::ChoosePendingEffect { .. } => Answer::Number(0),
                    DecisionKind::ChooseCards { min, .. } => {
                        Answer::Indices((0..usize::from(*min)).collect())
                    }
                    DecisionKind::YesNo | DecisionKind::Confirm => Answer::Bool(true),
                    other => panic!("unexpected decision {other:?}"),
                };
                e.answer_choice(answer);
            }
            assert!(e.decision().is_none());
            assert!(e.committed().players[1].battle.iter().all(|i| i.iid != 20));
            assert_eq!(e.committed().players[0].security.len(), 1);
        }
    }

    // [Main]: no face-up security → trash the top security card and place this Option face up on top.
    #[test]
    fn main_places_self_face_up_after_trashing_top_security() {
        let reg = Registry::new(vec![&CARD, &DREAPER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].battle.push(stack_of(1, &["T-DR"])); // a D-Reaper field card (＜colour＞ aside)
        g.players[0].hand = vec!["BT19-100".into()];
        g.players[0].security = vec![SecCard::down("T-DR".into())]; // 1 face-down security
        g.next_iid = 100;
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle); // the §15-7-4 gate
        let c = e.committed();
        // The old top security card was trashed; D-Reaper Zone is now the face-up top security card.
        assert_eq!(
            c.players[0].security.len(),
            1,
            "1 card (trashed 1, placed 1)"
        );
        assert_eq!(
            c.players[0].security.last().map(|s| s.card.as_str()),
            Some("BT19-100"),
            "D-Reaper Zone is the top security card"
        );
        assert!(
            c.players[0].security.last().is_some_and(|s| s.faceup),
            "placed FACE UP"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-DR"),
            "old top security trashed"
        );
    }

    // [Main]: a face-up security card already present → the effect can't activate (Q3179).
    #[test]
    fn main_blocked_when_face_up_security_present() {
        let reg = Registry::new(vec![&CARD, &DREAPER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].battle.push(stack_of(1, &["T-DR"]));
        g.players[0].hand = vec!["BT19-100".into()];
        g.players[0].security = vec![SecCard::up("T-DR".into())]; // already a face-up card
        g.next_iid = 100;
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        let c = e.committed();
        // The used Option was trashed (the §9-1-5 default), not placed on security.
        assert!(!c.players[0].security.iter().any(|s| s.card == "BT19-100"));
        assert!(c.players[0].trash.iter().any(|x| x == "BT19-100"));
    }

    // [Security]: play a [D-Reaper] card whose cost ≤ the Mother's digivolution count.
    #[test]
    fn security_plays_d_reaper_even_beside_a_non_d_reaper() {
        // Mother with 1 under-card → cap 1; a cost-0 D-Reaper in hand qualifies.
        let reg = Registry::new(vec![&CARD, &DREAPER, &MOTHER, &OPP, &NONDR]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 50;
        g.players[0].battle.push(stack_of(1, &["T-OPP"])); // p0 attacker
        g.players[1].battle.push(stack_of(10, &["T-DR", "T-MO"])); // p1 Mother, 1 under-card
        g.players[1].battle.push(stack_of(11, &["T-ND"]));
        g.players[1].hand = vec!["T-DR".into()]; // cost-0 D-Reaper to play (cap 1)
        g.players[1].security = vec!["BT19-100".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-DR")),
            "the cost-0 [D-Reaper] was played from hand for free"
        );
    }

    // §15-7-4: declining the gate trashes no security card and places nothing face up.
    #[test]
    fn declining_the_main_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &DREAPER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].battle.push(stack_of(1, &["T-DR"]));
        g.players[0].hand = vec!["BT19-100".into()];
        g.players[0].security = vec![SecCard::down("T-DR".into())];
        g.next_iid = 100;
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0].security.len(),
            1,
            "the security stack is untouched"
        );
        assert_eq!(
            c.players[0].security.last().map(|s| s.card.as_str()),
            Some("T-DR"),
            "the old top security card is still there"
        );
        assert!(
            !c.players[0].security.iter().any(|s| s.faceup),
            "nothing was placed face up"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "BT19-100"),
            "the declined Option still went to the trash (§9-1-5)"
        );
    }
}
