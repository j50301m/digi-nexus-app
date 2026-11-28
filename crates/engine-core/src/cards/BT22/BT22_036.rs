//! BT22-036 Chaperomon（シャペロモン） — Digimon / Yellow / Lv.5 / DP 7000 / play 7 / Ultimate / Virus /
//!   [Puppet][LIBERATOR].
//! Digivolve: Yellow Lv.4: Cost 3.
//! [Effect]
//!   {Hand} [Main] If you have [Arisa Kinosaki], by placing 1 [ShoeShoemon] from your trash as any of
//!     your [Shoemon]'s bottom digivolution card, it digivolves into this card for a digivolution cost
//!     of 3, ignoring digivolution requirements.
//!   ＜Overclock ([Puppet] Trait)＞
//! [Inherited] [All Turns] [Once Per Turn] When this Digimon would leave the battle area other than by
//!   your effects, by deleting 1 of your Tokens or other [Puppet] trait Digimon, it doesn't leave.
//! [Security] (none)
//!
//! References: Q4882, Q4883.

use crate::card_query::catalog::bt22_036 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt22_036::HAND_MAIN_GATE;
use crate::decision::prompt::catalog::bt22_036::HOST_PICK;
use crate::decision::prompt::catalog::bt22_036::LEAVE_GATE;
use crate::decision::prompt::catalog::bt22_036::LEAVE_PICK;

fn is_arisa(d: &FieldCard<'_>) -> bool {
    d.is_tamer() && d.matches_name(&query::NAME_EXACT_1)
}

/// Whether the controller has [Arisa Kinosaki] in play.
fn has_arisa(ctx: &Ctx) -> bool {
    ctx.game
        .battle(ctx.controller)
        .any(|i| top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| is_arisa(&d)))
}

/// The controller's [Shoemon] Digimon in play (name_is "シューモン").
fn shoemon_hosts(ctx: &Ctx) -> Vec<Iid> {
    ctx.game
        .battle(ctx.controller)
        .filter(|i| {
            top_card_def(ctx.game, ctx.registry, i.iid())
                .is_some_and(|d| d.is_digimon() && d.matches_name(&query::NAME_EXACT_2))
        })
        .map(|i| i.iid())
        .collect()
}

/// The first trash index of a [ShoeShoemon] Digimon.
fn shoeshoemon_trash_idx(ctx: &Ctx) -> Option<usize> {
    ctx.game.trash(ctx.controller).iter().position(|c| {
        ctx.registry.get(c).is_some_and(|d| {
            d.printed_card_type() == CardType::Digimon && query::NAME_EXACT_3.matches(&d)
        })
    })
}

/// §15-8-4 condition: Arisa in play AND a [ShoeShoemon] in trash AND a [Shoemon] in play.
fn can_activate(ctx: &Ctx) -> bool {
    has_arisa(ctx) && shoeshoemon_trash_idx(ctx).is_some() && !shoemon_hosts(ctx).is_empty()
}

/// `{Hand}[Main]`: place [ShoeShoemon] from trash under a [Shoemon], then that [Shoemon] digivolves
/// into Chaperomon for cost 3, ignoring requirements.
static HAND_MAIN_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| ctx.activating_hand_idx().is_some() && has_arisa(ctx),
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&HAND_MAIN_GATE),
        payment: CostPlan::One(CostPart::PlaceOwnTrashUnder {
            host: CostPlacementHost::Field {
                candidates: shoemon_hosts,
                prompt: &HOST_PICK,
                auto_single: true,
            },
            accept: |d| {
                d.printed_card_type() == CardType::Digimon && query::NAME_EXACT_3.matches(&d)
            },
            count: CostCardCount::Exact(1),
            auto_all: true,
            prompt: &common::CARD_PLACEMENT_PICK,
            below_top: false,
        }),
        benefit: &EffectStage::Process(|ctx, input| {
            let Some(host) = input.paid().and_then(|paid| paid.placement_host(0)) else {
                return Ok(Outcome::Nothing);
            };
            let Some(hand_index) = ctx.activating_hand_idx() else {
                return Ok(Outcome::Nothing);
            };
            {
                Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
                    controller: ctx.controller,
                    target: host,
                    hand_index,
                    payment: Payment::Specified(3),
                    requirements: crate::effect_evolution::catalog::bt22_036::IGNORE_ALL.mode(),
                    lines: LineScope::PrintedRequirements,
                    line_cost_cap: None,
                }]))
            }
        }),
    }),
};

/// inherited `[All Turns][OPT]` `When::WouldLeave` self-prevent (ST19-11): by deleting a Token / other
/// [Puppet] Digimon, this Digimon doesn't leave (other than by your effect).
static WOULD_LEAVE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::WouldLeave { iid, by_player, .. } = ctx.event.clone() else {
            return false;
        };
        if by_player == Some(ctx.controller) {
            return false; // "other than by your effects"
        }
        let Some(host) = ctx.self_iid.clone() else {
            return false;
        };
        if iid != host {
            return false; // self-replacement only
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&LEAVE_GATE),
        payment: CostPlan::One(CostPart::DeleteField {
            may_decline: false,
            candidates: |ctx| {
                let Some(host) = ctx.self_iid.clone() else {
                    return vec![];
                };
                ctx.all_digimons(Filter::your_digimon().exclude(Some(host)))
                    .into_iter()
                    .filter(|i| {
                        top_card_def(ctx.game, ctx.registry, i).is_some_and(|d| {
                            d.is_token()
                                || crate::card_query::catalog::bt22_036::TRAIT_EXACT_1.matches(&d)
                        })
                    })
                    .collect()
            },
            read: None,
            prompt: &LEAVE_PICK,
        }),
        benefit: &EffectStage::Replace(|_, _| Replace::PreventLeave),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT22-036",
    name: "シャペロモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::PUPPET, crate::TypeTrait::LIBERATOR],
    properties: &[Property::Overclock {
        trait_: "パペット型",
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "{Hand} [Main]",
                "{手札}【メイン】",
                "｛手牌｝【主要】",
                "{手牌}【主要】",
            )),
            text: PromptText::new(
                "{Hand} [Main] If you have [Arisa Kinosaki], by placing 1 [ShoeShoemon] from your trash as any of your [Shoemon]'s bottom digivolution card, it digivolves into this card for a digivolution cost of 3, ignoring digivolution requirements.＜Overclock ([Puppet] Trait)＞",
                "{手札}【メイン】自分の「城之崎有紗」がいるなら、自分のトラッシュから、「シューシューモン」1枚を自分の「シューモン」の進化元の下に置くことで、そのデジモンをこのカードに進化条件を無視して進化コスト3で進化させる。≪オーバークロック《特徴「パペット型」》≫",
                "｛手牌｝【主要】若場上存在我方的「城之崎有紗」，從我方廢卡區中，將1張「溜溜鞋獸」放置在我方「鞋子獸」的進化元下面，該數碼寶貝可無視進化條件耗費進化消耗值3進化成這張卡片。《超頻《「玩偶型」特徵》》",
                "{手牌}【主要】若我方的场上存在“城之崎有纱”，则可从我方的废弃区中，将1张“靴靴兽”置于我方“鞋鞋兽”的进化源最下方，并将该数码宝贝无视进化条件且支付3费用进化成此卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When this Digimon would leave the battle area other than by your effects, by deleting 1 of your Tokens or other [Puppet] trait Digimon, it doesn't leave.",
                "【お互いのターン】[ターンに1回]このデジモンが自分の効果以外でバトルエリアを離れるとき、自分のトークンか特徴に「パペット型」を持つ他の自分のデジモン1体を消滅させることで、離れない。",
                "【雙方回合】［每回合1次］此數碼寶貝因我方效果以外的原因離開戰鬥區時，消滅我方的指示物或我方1隻其他擁有「玩偶型」特徵的數碼寶貝，即不會離開。",
                "【双方的回合】[每回合1次]当此数码宝贝因我方效果以外的方式将要离开战斗区时，可消灭我方的1张替代卡或我方另1只拥有“玩偶型”特征的数码宝贝，并使此数码宝贝不会离开。",
            ),
        },
    ],
    effects: &[
        Effect::staged_option_use(StagedProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: Some(EffectCondition::AtActivation(can_activate)),
            stages: &HAND_MAIN_STAGES,
        }),
        Effect::staged(
            When::WouldLeave,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                stages: &WOULD_LEAVE_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static ARISA: CardDef = CardDef {
        number: "T-ARISA",
        name: "城之崎有紗",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SHOEMON: CardDef = CardDef {
        number: "T-SHOE",
        name: "シューモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::PUPPET],
        ..CardDef::EMPTY
    };
    static SHOESHOE: CardDef = CardDef {
        number: "T-SS",
        name: "シューシューモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(6),
        traits: &[crate::TypeTrait::PUPPET],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // {Hand}[Main]: place ShoeShoemon under Shoemon, digivolve into Chaperomon for cost 3.
    #[test]
    fn hand_main_assembles_and_digivolves() {
        let reg = Registry::new(vec![&CARD, &ARISA, &SHOEMON, &SHOESHOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-ARISA"])); // Arisa
        g.players[0].battle.push(inst(2, &["T-SHOE"])); // a Shoemon host
        g.players[0].hand = vec!["BT22-036".into()];
        g.players[0].trash = vec!["T-SS".into()]; // ShoeShoemon in trash
        g.players[0].deck = vec!["T-SHOE".into(); 3]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateHandMain {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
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
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("host");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("BT22-036"),
            "Chaperomon stacked on the Shoemon"
        );
        assert!(
            host.stack().iter().any(|x| x == "T-SS"),
            "ShoeShoemon placed under as the cost"
        );
        assert_eq!(crate::memory_from(c, 0), 5, "paid cost 3 (8 → 5)");
    }

    // Not offered without Arisa.
    #[test]
    fn not_offered_without_arisa() {
        let reg = Registry::new(vec![&CARD, &ARISA, &SHOEMON, &SHOESHOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 40;
        g.players[0].battle.push(inst(2, &["T-SHOE"]));
        g.players[0].hand = vec!["BT22-036".into()];
        g.players[0].trash = vec!["T-SS".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::ActivateHandMain {
            player: 0,
            hand_idx: 0,
        });
        assert_eq!(
            r,
            StepResult::Idle,
            "no Arisa → the [Main] is not activatable"
        );
        assert_eq!(e.committed().players[0].hand, vec!["BT22-036".to_string()]);
    }

    static TOP_CARD: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    // An opponent Option that deletes iid 1 (an opp-effect leave).
    static OPP_DELETE: CardDef = CardDef {
        number: "T-OD",
        name: "OppDelmon",
        card_type: CardType::Option,
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                    iid: ctx.game.test_reference(1),
                }]))
            },
        })],
        ..CardDef::EMPTY
    };

    // Inherited [All Turns][Once Per Turn] (effect index 1): an opponent effect deletes Chaperomon
    // → delete a [Puppet] Digimon instead, so it doesn't leave.
    #[test]
    fn would_leave_prevents_by_deleting_puppet() {
        let reg = Registry::new(vec![&CARD, &TOP_CARD, &SHOEMON, &OPP_DELETE]);
        let mut g = Game::new();
        g.turn = 1; // opponent (p1) acts on their turn
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = -5; // memory on p1's side so the option-use doesn't flip the turn
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT22-036", "T-TOP"])); // Chaperomon buried under the top card
        g.players[0].battle.push(inst(2, &["T-SHOE"])); // a [Puppet] Digimon to sacrifice
        g.players[1].hand = vec!["T-OD".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::UseOption {
                player: 1,
                hand_idx: 0,
            },
            &[Answer::Optional(Some(Box::new(Answer::Iids(vec![2]))))],
        );
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "Chaperomon stayed on the field"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the [Puppet] Digimon was deleted as the cost"
        );
    }

    #[test]
    fn overclock_property() {
        assert!(CARD.properties.contains(&Property::Overclock {
            trait_: "パペット型"
        }));
    }

    // §15-7-2 (Q5599): the [Puppet] Digimon meant to pay can't be deleted by effects, so the
    // cost goes unpaid — and an unpaid cost buys no prevention. Chaperomon's host leaves after all.
    #[test]
    fn an_undeletable_puppet_lets_the_leave_through() {
        let reg = Registry::new(vec![&CARD, &TOP_CARD, &SHOEMON, &OPP_DELETE]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = -5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT22-036", "T-TOP"]));
        let mut sac = inst(2, &["T-SHOE"]);
        sac.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::DeletionByEffects),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(sac);
        g.players[1].hand = vec!["T-OD".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::UseOption {
                player: 1,
                hand_idx: 0,
            },
            &[],
        );
        assert!(
            !e.events()
                .iter()
                .any(|event| matches!(event, ClientEvent::ProcessingConditionUnmet { .. })),
            "no payment was attempted"
        );
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 2),
            "the immune [Puppet] survived — the cost went unpaid"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "§15-7-2: an unpaid cost buys no prevention — the host left"
        );
    }

    // §15-7-4: declining the gate places nothing, digivolves nothing, and leaves the box offered.
    #[test]
    fn declining_the_hand_main_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &ARISA, &SHOEMON, &SHOESHOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-ARISA"]));
        g.players[0].battle.push(inst(2, &["T-SHOE"]));
        g.players[0].hand = vec!["BT22-036".into()];
        g.players[0].trash = vec!["T-SS".into()];
        let before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateHandMain {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0].trash.len(),
            1,
            "the [ShoeShoemon] stayed in the trash"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .map(|i| i.stack().len()),
            Some(1),
            "nothing was placed under the [Shoemon]"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "BT22-036"),
            "the card stayed in hand"
        );
        assert_eq!(crate::memory_from(c, 0), before, "no cost was paid");
        assert!(
            crate::legal_actions(c, &reg)
                .expect("board query settles")
                .iter()
                .any(|a| matches!(
                    a,
                    Action::ActivateHandMain {
                        player: 0,
                        hand_idx: 0
                    }
                )),
            "the {{Hand}}[Main] is still offered"
        );
    }
}
