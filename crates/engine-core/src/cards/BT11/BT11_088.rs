//! BT11-088 Bagramon（バグラモン） — Purple Digimon, Lv.6, DP 13000, play cost 14, Mega, [Demon Lord]/[Bagra Army],
//! Virus.
//! Digivolve: Purple/Black Lv.5: Cost 5.
//! Effect: [On Play][When Digivolving] If your opponent has 1 or fewer Digimon in play, look at your
//!           opponent's hand and trash 1 card in it. If your opponent has 2 or more Digimon in play,
//!           place 1 of your opponent's Digimon under 1 of your opponent's other Digimon as its bottom
//!           digivolution card.
//!         [All Turns][Once Per Turn] When an opponent's Digimon digivolves or an effect adds cards to
//!           the digivolution cards of an opponent's Digimon, by trashing 1 card in this Digimon's
//!           digivolution cards, trash the top card of your opponent's security stack.
//! Inherited: (none)
//! Security: (none)
//!
//! - digivolve: the printed Purple/Black Lv.5 cost 5 line authored as TWO single-colour OR lines.
//!
//! References: Q2113, Q5207, §15-7.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt11_088::HAND_TRASH_PICK;
use crate::decision::prompt::catalog::bt11_088::PLACE_HOST_PICK;
use crate::decision::prompt::catalog::bt11_088::PLACE_SOURCE_PICK;
use crate::decision::prompt::catalog::bt11_088::SECURITY_TRASH_GATE;

fn count_opponent_digimon(ctx: &Ctx, opp: Pid) -> usize {
    ctx.game
        .battle(opp)
        .filter(|i| top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_digimon()))
        .count()
}

fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    let opp = 1 - ctx.controller;
    if count_opponent_digimon(ctx, opp) <= 1 {
        let Some(index) =
            ctx.search_opponent_hand_prompt(&HAND_TRASH_PICK, PickIntent::Search(CardZone::Hand))?
        else {
            return place_opponent(ctx);
        };
        return Ok(Outcome::then_sequence(
            vec![Op::TrashFromHand {
                player: opp,
                indices: vec![index],
            }],
            |ctx, _| place_opponent(ctx),
        ));
    }
    place_opponent(ctx)
}

fn place_opponent(ctx: &Ctx) -> RunResult {
    // "place 1 of your opponent's Digimon under 1 of your opponent's OTHER Digimon" — pick the
    // SOURCE, then a DIFFERENT host (both the opponent's Digimon). The placed Digimon leaves play
    // (Q2113). `Op::PlaceUnderAsDigivolution` places the SOURCE's top under the HOST at the bottom.
    let opp_digimon = ctx.all_digimons(Filter::opponent_digimon());
    if opp_digimon.len() < 2 {
        return Ok(Outcome::Nothing);
    }
    let Some(source) = ctx
        .pick_from_iids_prompt(opp_digimon.clone(), 1, 1, &PLACE_SOURCE_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    let hosts: Vec<Iid> = opp_digimon
        .into_iter()
        .filter(|iid| *iid != source)
        .collect();
    if hosts.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(host) = ctx
        .pick_from_iids_prompt(hosts, 1, 1, &PLACE_HOST_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::PlaceUnderAsDigivolution {
        source,
        host,
    }]))
}

static M4_REACTOR_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::OpponentDigivolvedOrStackAddedTo { owner, .. } = ctx.event.clone() else {
            return false;
        };

        if owner == ctx.controller {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SECURITY_TRASH_GATE),
        payment: CostPlan::One(CostPart::TrashSelfDigivolution {
            count: 1,
            prompt: &crate::ctx::CHOSEN_TRASH_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let opp = 1 - ctx.controller;

            Ok(Outcome::Sequence(vec![Op::TrashSecurityTop {
                player: opp,
                n: 1,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT11-088",
    name: "バグラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(14),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::DEMON_LORD, crate::TypeTrait::BAGRA_ARMY],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play][When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play][When Digivolving] If your opponent has 1 or fewer Digimon in play, look at your opponent's hand and trash 1 card in it. If your opponent has 2 or more Digimon in play, place 1 of your opponent's Digimon under 1 of your opponent's other Digimon as its bottom digivolution card.",
                "【登場時】【進化時】相手のデジモンが1体以下のとき、相手の手札全てを確認し、その中から1枚を破棄する。相手のデジモンが2体以上のとき、相手のデジモン1体を他の相手のデジモン1体の進化元の下に置く。",
                "【登場時】【進化時】對方的數碼寶貝1隻以下時，確認對方全數手牌，並廢除其中1張手牌。對方的數碼寶貝2隻以上時，將對方1隻數碼寶貝放置在對方1隻其他數碼寶貝的進化元下面。",
                "【登场时】【进化时】当对方场上存在的数码宝贝不多于1只时，确认对方的所有手牌，并丢弃其中的1张。当对方的场上存在2只或更多数码宝贝时，将对方1只数码宝贝置于对方另1只数码宝贝的进化源最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-r2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns][Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns][Once Per Turn] When an opponent's Digimon digivolves or an effect adds cards to the digivolution cards of an opponent's Digimon, by trashing 1 card in this Digimon's digivolution cards, trash the top card of your opponent's security stack.",
                "【お互いのターン】[ターンに1回]相手のデジモンが進化したときか、効果で相手のデジモンの進化元が増えたとき、このデジモンの進化元を、選んで1枚破棄することで、相手のセキュリティを上から1枚破棄する。",
                "【雙方回合】［每回合1次］對方的數碼寶貝進化時，或對方因效果而增加數碼寶貝的進化元時，選擇並廢除1張此數碼寶貝的進化元卡，並從對方安全區最上面廢除1張卡片。",
                "【双方的回合】[每回合1次]当对方的数码宝贝进化时，或当对方数码宝贝的进化源因效果而增加时，可选择并丢弃此数码宝贝的1张进化源，并丢弃对方安防区最上方的1张卡牌。",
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
            When::WhenOpponentDigivolvesOrStackAdded,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1, // [Once Per Turn]
                condition: None,
                stages: &M4_REACTOR_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC5: CardDef = CardDef {
        number: "T-S5",
        name: "Lv5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static HANDCARD: CardDef = CardDef {
        number: "T-HC",
        name: "Handmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SEC: CardDef = CardDef {
        number: "T-SEC",
        name: "Secmon",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };
    // A Lv.3 → Lv.4 the opponent digivolves (drives the M4 reactor).
    static LV3: CardDef = CardDef {
        number: "T-L3",
        name: "Lv3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static LV4: CardDef = CardDef {
        number: "T-L4",
        name: "Lv4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 0,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving] with ≤1 opponent Digimon: look at opp hand, trash 1 card.
    #[test]
    fn few_opponent_digimon_trashes_hand_card() {
        let reg = Registry::new(vec![&CARD, &SRC5, &FOE, &HANDCARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-S5"]));
        g.players[0].hand = vec!["BT11-088".into()];
        g.players[0].deck = vec!["T-FOE".into()]; // §8-1-3 draw fodder
        g.players[1].battle.push(inst(10, &["T-FOE"])); // 1 opponent Digimon (≤1)
        g.players[1].hand = vec!["T-HC".into(), "T-HC".into()];
        let opp_hand_before = g.players[1].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[1].hand.len(),
            opp_hand_before - 1,
            "1 opponent hand card trashed"
        );
    }

    // effects[0] [On Play] (a direct hand play, not a digivolution): with ≤1 opponent Digimon, look
    // at opp hand and trash 1 card — exercises effects[0] specifically.
    #[test]
    fn on_play_from_hand_trashes_hand_card() {
        let reg = Registry::new(vec![&CARD, &FOE, &HANDCARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT11-088".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        g.players[1].hand = vec!["T-HC".into(), "T-HC".into()];
        let opp_hand_before = g.players[1].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[1].hand.len(),
            opp_hand_before - 1,
            "1 opponent hand card trashed via the direct-play [On Play] box"
        );
    }

    // [When Digivolving] with ≥2 opponent Digimon: place 1 opp Digimon under another (it leaves play).
    #[test]
    fn many_opponent_digimon_places_one_under_another() {
        let reg = Registry::new(vec![&CARD, &SRC5, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-S5"]));
        g.players[0].hand = vec!["BT11-088".into()];
        g.players[0].deck = vec!["T-FOE".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        g.players[1].battle.push(inst(11, &["T-FOE"])); // 2 opponent Digimon (≥2)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(vec![options[0]]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(crate::card_test_choices::first_complete_selection(
                    &e.decision().unwrap().kind,
                )),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // One of the two opponent Digimon left the battle area (placed under the other).
        assert_eq!(
            c.players[1].battle.len(),
            1,
            "1 opponent Digimon left play (placed under the other)"
        );
    }

    // §15-1-3 (gate, Q5207): an opponent Digimon immune to opponent effects can be NEITHER
    // the placed-under source NOR the host — the `Op::PlaceUnderAsDigivolution` is a no-op for it.
    #[test]
    fn place_under_skips_effect_immune_target() {
        let reg = Registry::new(vec![&CARD, &SRC5, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-S5"]));
        g.players[0].hand = vec!["BT11-088".into()];
        g.players[0].deck = vec!["T-FOE".into()];
        // BOTH opponent Digimon carry "isn't affected by opponent's effects" → neither can be placed
        // under / host, so the place-under op no-ops regardless of which the controller picks.
        let mut foe10 = inst(10, &["T-FOE"]);
        foe10.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::OpponentDigimonEffects),
            crate::DurationData::UntilNextTurn,
        ));
        let mut foe11 = inst(11, &["T-FOE"]);
        foe11.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::OpponentDigimonEffects),
            crate::DurationData::UntilNextTurn,
        ));
        g.players[1].battle.push(foe10);
        g.players[1].battle.push(foe11);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(vec![options[0]]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // Neither immune opponent Digimon left play — the place-under was a no-op.
        assert_eq!(
            c.players[1].battle.len(),
            2,
            "immune opponent Digimon can't be placed under (no-op)"
        );
    }

    // [All Turns][OPT] M4: an opponent's digivolve, with a dv-card to trash, trashes the opponent's
    // top security card.
    #[test]
    fn opponent_digivolve_trashes_opponent_security() {
        let reg = Registry::new(vec![&CARD, &SRC5, &LV3, &LV4, &SEC]);
        let mut g = Game::new();
        g.turn = 1; // opponent's (p1's) turn — they digivolve
        g.phase = Phase::Main;
        g.turn_count = 9;
        g.memory = -3;
        g.next_iid = 40;
        // p0's Bagramon (the observer) with a dv-card to pay the cost.
        g.players[0].battle.push(inst(1, &["T-S5", "BT11-088"]));
        // p1's Lv.3 source + a Lv.4 hand card to digivolve into.
        g.players[1].battle.push(inst(10, &["T-L3"]));
        g.players[1].hand = vec!["T-L4".into()];
        g.players[1].security = vec!["T-SEC".into(), "T-SEC".into()];
        let sec_before = g.players[1].security.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 1,
            hand_idx: 0,
            target: 10,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, min, .. } => e.answer_choice(Answer::Iids(
                    options.into_iter().take(usize::from(min)).collect(),
                )),
                kind @ (DecisionKind::ChooseGrouped { .. }
                | DecisionKind::ChooseMaterials { .. }) => {
                    e.answer_choice(crate::card_test_choices::first_complete_selection(&kind))
                } // pay the cost to trash security
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[1].security.len(),
            sec_before - 1,
            "the opponent's top security card was trashed by the M4 reactor"
        );
    }

    #[test]
    fn buried_darknessbagramon_does_not_supply_its_top_only_absorption() {
        let reg = Registry::new(vec![
            &CARD,
            &crate::cards::card_ex10_059::CARD,
            &crate::cards::card_bt5_087::CARD,
            &LV3,
            &LV4,
            &SEC,
        ]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 9;
        g.memory = -3;
        g.next_iid = 40;
        g.players[0]
            .battle
            .push(inst(1, &["BT11-088", "EX10-059", "BT5-087"]));
        g.players[1].battle.push(inst(10, &["T-L3"]));
        g.players[1].hand = vec!["T-L4".into()];
        g.players[1].security = vec!["T-SEC".into(); 3];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 1,
                hand_idx: 0,
                target: 10
            }),
            StepResult::Idle
        );
        assert_eq!(e.committed().players[1].security.len(), 3);
    }

    #[test]
    fn absorbed_pending_belongs_to_the_copy_still_providing_it() {
        let reg = Registry::new(vec![
            &CARD,
            &crate::cards::card_ex10_059::CARD,
            &LV3,
            &LV4,
            &SEC,
        ]);
        for first_payment in [0, 1] {
            let mut g = Game::new();
            g.turn = 1;
            g.phase = Phase::Main;
            g.turn_count = 9;
            g.memory = -3;
            g.next_iid = 40;
            g.players[0]
                .battle
                .push(inst(1, &["BT11-088", "BT11-088", "EX10-059"]));
            g.players[1].battle.push(inst(10, &["T-L3"]));
            g.players[1].hand = vec!["T-L4".into()];
            g.players[1].security = vec!["T-SEC".into(); 3];
            let mut e = Engine::new(g, &reg);
            let mut result = e.act(Action::Digivolve {
                player: 1,
                hand_idx: 0,
                target: 10,
            });
            let mut saw_both = false;
            for _ in 0..20 {
                if result != StepResult::AwaitDecision {
                    break;
                }
                let answer = match e.decision().unwrap().kind.selection_kind().clone() {
                    DecisionKind::ChoosePendingEffect { options } => {
                        assert_eq!(options.len(), 2);
                        saw_both = true;
                        Answer::Number(0)
                    }
                    DecisionKind::YesNo | DecisionKind::Confirm => Answer::Bool(true),
                    DecisionKind::ChooseCards { options, .. } => {
                        assert!(options.iter().all(|card| card == "BT11-088"));
                        Answer::Indices(vec![if options.len() == 2 { first_payment } else { 0 }])
                    }
                    other => panic!("unexpected choice: {other:?}"),
                };
                result = e.answer_choice(answer);
            }
            assert!(saw_both);
            assert_eq!(result, StepResult::Idle);
            assert_eq!(
                e.committed().players[1].security.len(),
                if first_payment == 0 { 1 } else { 2 },
                "removing the active copy keeps the sibling pending despite its shifted slot; removing the sibling cancels its pending"
            );
        }
    }

    // 「このデジモンの進化元を、選んで1枚破棄することで」 — with TWO digivolution cards the
    // cost is a real choice, and the card the PLAYER named is the one that pays. (this
    // box hardcoded stack index 0, so the oldest card always paid and this test's T-S5 would be gone.)
    #[test]
    fn the_player_picks_which_digivolution_card_pays_the_cost() {
        let reg = Registry::new(vec![&CARD, &SRC5, &LV3, &LV4, &SEC]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 9;
        g.memory = -3;
        g.next_iid = 40;
        // p0's Bagramon over TWO distinct digivolution cards: T-S5 (bottom) and T-L3.
        g.players[0]
            .battle
            .push(inst(1, &["T-S5", "T-L3", "BT11-088"]));
        g.players[1].battle.push(inst(10, &["T-L3"]));
        g.players[1].hand = vec!["T-L4".into()];
        g.players[1].security = vec!["T-SEC".into(), "T-SEC".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 1,
            hand_idx: 0,
            target: 10,
        });
        let mut asked_which = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::ChooseCards { options, .. } => {
                    assert_eq!(
                        options,
                        vec!["T-S5".to_string(), "T-L3".to_string()],
                        "both digivolution cards are candidates, bottom-first"
                    );
                    asked_which = true;
                    e.answer_choice(Answer::Indices(vec![1])) // pay with the NEWER one
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert!(asked_which, "a 1-of-2 cost must ask which card pays");
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("バグラモン");
        assert_eq!(
            me.stack(),
            vec!["T-S5".to_string(), "BT11-088".to_string()],
            "the chosen card paid; the one the player kept is still a digivolution card"
        );
        assert!(c.players[0].trash.iter().any(|x| x == "T-L3"));
    }
}
