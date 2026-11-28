//! EX6-042 RaijiLudomon.
//! digimon; black; play cost 7; level 5; DP 7000.
//! Traits: Armor, Legend-Arms.
//! Form: Ultimate. Attribute: Data.
//! Digivolve:
//! black Lv.4: Cost 3.
//! Effect:
//! [Special Digivolution Condition] [Digivolve] Lv.4 w/[Legend-Arms] trait: Cost 3
//! {Hand} [Main] By paying 2 cost and placing this card as 1 of your [Legend-Arms] trait or 1 of your level 5 Digimon's bottom digivolution card, until the end of your opponent's turn, 1 of their Digimon gains "[Start of Your Main Phase] This Digimon attacks."[Your Turn] [Once Per Turn] When an effect adds to this Digimon's digivolution cards, it gains ＜Blocker＞ and ＜Reboot＞ until the end of your opponent's turn.
//! Inherited:
//! [All Turns] [Once Per Turn] When this Digimon would be deleted other than by one of your effects, by trashing 1 card with the [Legend-Arms] trait from this Digimon's digivolution cards, prevent that deletion.
//! Security:
//! None.

use crate::cards::prelude::*;

/// Host eligibility for the `{Hand}[Main]` placement: "1 of your [Legend-Arms] trait or 1 of your
/// level 5 Digimon".
fn host_ok(def: &impl CardTraits) -> bool {
    legend_arms(def, &crate::card_query::catalog::ex6_042::TRAIT_EXACT_1) || def.is_level(5)
}

/// Q3764: the whole `{Hand}[Main]` is one activation condition — offer only with an eligible host.
fn has_host(ctx: &Ctx) -> bool {
    ctx.all_digimons(Filter::your_digimon())
        .into_iter()
        .any(|iid| top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| host_ok(&d)))
}

use crate::decision::prompt::catalog::ex6_042::GRANT_PICK;
use crate::decision::prompt::catalog::ex6_042::HAND_MAIN_GATE;
use crate::decision::prompt::catalog::ex6_042::PLACE_HOST_PROMPT;
use crate::decision::prompt::catalog::ex6_042::PREVENT_GATE;
use crate::decision::prompt::catalog::ex6_042::PREVENT_PICK;

static HAND_MAIN_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&HAND_MAIN_GATE),
    payment: CostPlan::Prepared(IndependentCosts::new(
        CostStep::pay_memory(2),
        CostStep::place_hand(
            |ctx| {
                ctx.all_digimons(Filter::your_digimon())
                    .into_iter()
                    .filter(|iid| {
                        top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| host_ok(&d))
                    })
                    .collect()
            },
            &PLACE_HOST_PROMPT,
            false,
            true,
        ),
    )),
    benefit: &EffectStage::Process(|ctx, _input| {
        {
            // Grant 1 opponent Digimon the forced-attack body (mandatory once placed; no target ⇒
            // skip). "until the end of your opponent's turn" — the {Hand}[Main] resolves on YOUR
            // turn, so `until_their_turn_end` = `UntilNextTurn`.
            let Some(iid) =
                ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &GRANT_PICK)?
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::GrantEffect {
                targets: vec![iid],
                source: "EX6-042".to_string(),
                effect_idx: 2, // the granted "[Start of Your Main Phase] This Digimon attacks" body
                expires: until_their_turn_end(ctx),
            }]))
        }
    }),
});

/// `[Your Turn][Once Per Turn]` `When::WhenUnderPlaced`: when an effect adds to THIS Digimon's dv
/// cards, it gains ＜Blocker＞ + ＜Reboot＞ until the opponent's turn ends.
fn when_under_placed(ctx: &Ctx) -> RunResult {
    let Some(self_iid) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    match ctx.event.clone() {
        Event::UnderPlaced { host, .. } if host == self_iid => {
            // "[Your Turn]" gated → always your turn, so `until_their_turn_end` = `UntilNextTurn`.
            let dur = until_their_turn_end(ctx);
            Ok(Outcome::Sequence(vec![
                Op::GrantKeyword {
                    targets: vec![self_iid.clone()],
                    keyword: Kw::Blocker,
                    duration: dur.clone(),
                },
                Op::GrantKeyword {
                    targets: vec![self_iid],
                    keyword: Kw::Reboot,
                    duration: dur,
                },
            ]))
        }
        _ => Ok(Outcome::Nothing),
    }
}

/// Granted `[Start of Your Main Phase]` body: the host attacks (re-enters real §11-2 via ForceAttack).
fn granted_attacks(ctx: &Ctx) -> RunResult {
    match ctx.self_iid.clone() {
        Some(host) => Ok(Outcome::Sequence(vec![Op::ForceAttack {
            attacker: host,
            end_of_turn: false,
            suspend: true,
            digimon_only: false,
        }])),
        None => Ok(Outcome::Nothing),
    }
}

/// Inherited `[All Turns][Once Per Turn]` `When::WouldLeave`: when THIS Digimon (the carrier) would
/// be DELETED other than by your effects, by trashing 1 [Legend-Arms] dv card, prevent it.
static WOULD_LEAVE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::WouldLeave {
            iid,
            by_player,
            kind,
            ..
        } = ctx.event.clone()
        else {
            return false;
        };
        // "When this Digimon would be DELETED" — a deletion only (not a return / place-under leave).
        if kind != LeaveKind::Deleted {
            return false;
        }
        // "other than by one of your effects": your OWN effect causing it does not trigger this. A battle
        // deletion has `by_player == None` (not your effect) → still prevented.
        if by_player == Some(ctx.controller) {
            return false;
        }
        let Some(host) = ctx.self_iid.clone() else {
            return false;
        };
        // A SELF-replacement only: another instance's leave (M7 board sweep) must not prompt or burn OPT.
        if iid != host {
            return false;
        }
        // Cost: 1 [Legend-Arms] card from THIS Digimon's digivolution cards (Q3768: RaijiLudomon itself,
        // when it is a [Legend-Arms] dv card, is a valid cost).
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PREVENT_GATE),
        payment: CostPlan::One(CostPart::TrashMatchingDigivolution {
            hosts: |ctx| ctx.self_iid.clone().into_iter().collect(),
            accept: Some(|d| legend_arms(&d, &crate::card_query::catalog::ex6_042::TRAIT_EXACT_1)),
            count: CostCardCount::Exact(1),
            prompt: &PREVENT_PICK,
            auto_all: false,
        }),
        benefit: &EffectStage::Replace(|_, _| Replace::PreventLeave),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX6-042",
    name: "ライジルドモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] Lv.4 w/[Legend-Arms] trait: Cost 3.
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["Legend-Arms"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::ARMOR, crate::TypeTrait::LEGEND_ARMS],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "{Hand} [Main]",
                "［手札］【メイン】",
                "［手牌］【主要】",
                "[手牌]【主要】",
            )),
            text: PromptText::new(
                "{Hand} [Main] By paying 2 cost and placing this card as 1 of your [Legend-Arms] trait or 1 of your level 5 Digimon's bottom digivolution card, until the end of your opponent's turn, 1 of their Digimon gains \"[Start of Your Main Phase] This Digimon attacks.\"",
                "［手札］【メイン】2コスト支払い、このカードを特徴に「Legend-Arms」を持つかLv.5の自分のデジモン1体の進化元の下に置くことで、相手のターン終了まで、相手のデジモン1体に「【自分のメインフェイズ開始時】このデジモンでアタックする。」の効果を与える。",
                "［手牌］【主要】耗費2消耗值，將這張卡片放置在我方1隻擁有「Legend-Arms」特徵或Lv.5的數碼寶貝的進化元下面，在對方回合結束前，造成對方1隻數碼寶貝「【我方主要階段開始時】使用此數碼寶貝進行攻擊。」的效果。",
                "[手牌]【主要】可支付2费用，然后将此卡牌置于我方1只拥有“Legend-Arms”特征或Lv.5的数码宝贝的进化源最下方，直到对方的回合结束为止，给与对方的1只数码宝贝“【我方的主要阶段开始时】用此数码宝贝进行攻击。”效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[3],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When this Digimon would be deleted other than by one of your effects, by trashing 1 card with the [Legend-Arms] trait from this Digimon's digivolution cards, prevent that deletion.",
                "【お互いのターン】[ターンに1回]このデジモンが自分の効果以外で消滅するとき、このデジモンの進化元から、特徴に「Legend-Arms」を持つカード1枚を破棄することで、消滅しない。",
                "【雙方回合】［每回合1次］此數碼寶貝因我方效果以外的原因即將消滅時，從此數碼寶貝的進化元中，廢除1張擁有「Legend-Arms」特徵的卡片，即不會消滅。",
                "【双方的回合】[每回合1次]当此数码宝贝因我方效果以外的方式将要被消灭时，可从此数码宝贝的进化源中，丢弃1张拥有“Legend-Arms”特征的卡牌，并使此数码宝贝不会被消灭。",
            ),
        },
        EffectText {
            passive: &[],
            id: "granted-1",
            registrations: &[2],
            section: EffectSection::Granted,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase]",
                "【自分のメインフェイズ開始時】",
                "【我方主要階段開始時】",
                "【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] This Digimon attacks.",
                "【自分のメインフェイズ開始時】このデジモンでアタックする。",
                "【我方主要階段開始時】使用此數碼寶貝進行攻擊。",
                "【我方的主要阶段开始时】用此数码宝贝进行攻击。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn] [Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn] [Once Per Turn] When an effect adds to this Digimon's digivolution cards, it gains ＜Blocker＞ and ＜Reboot＞ until the end of your opponent's turn.",
                "【自分のターン】[ターンに1回]効果でこのデジモンの進化元が増えたとき、相手のターン終了まで、このデジモンは≪ブロッカー≫と≪再起動≫を得る。",
                "【我方回合】［每回合1次］因效果增加此數碼寶貝的進化元時，在對方回合結束前，此數碼寶貝獲得《格擋》和《再起動》。",
                "【我方的回合】[每回合1次]当此数码宝贝的进化源因效果而增加时，直到对方的回合结束为止，此数码宝贝获得《阻挡者》和《重启》效果。",
            ),
        },
    ],
    effects: &[
        Effect::staged_option_use(StagedProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: Some(EffectCondition::AtActivation(has_host)),
            stages: &HAND_MAIN_STAGES,
        }),
        Effect::new(
            When::WhenUnderPlaced,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| when_under_placed(ctx),
            },
        ),
        Effect::new(
            When::StartOf(Phase::Main),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Granted,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| granted_attacks(ctx),
            },
        ),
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

    static LA_HOST: CardDef = CardDef {
        number: "T-LAHOST",
        name: "LegendHost",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        traits: &[crate::TypeTrait::LEGEND_ARMS],
        ..CardDef::EMPTY
    };
    static LV5_HOST: CardDef = CardDef {
        number: "T-LV5",
        name: "Lv5host",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static LV4_PLAIN: CardDef = CardDef {
        number: "T-LV4",
        name: "Lv4plain",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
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
    // A non-[Legend-Arms] Lv.3 source, so the dv-card trash cost has a legal vs illegal case.
    static PLAIN3: CardDef = CardDef {
        number: "T-P3",
        name: "Plain3",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // {Hand}[Main] not offered without an eligible [Legend-Arms]/Lv.5 host (Q3764).
    #[test]
    fn hand_main_only_legal_with_eligible_host() {
        let reg = Registry::new(vec![&CARD, &LV4_PLAIN, &LA_HOST, &LV5_HOST]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.players[0].battle.push(inst(1, &["T-LV4"])); // Lv.4 plain, not a host
        g.players[0].hand = vec!["EX6-042".into()];
        assert!(
            !legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateHandMain {
                    player: 0,
                    hand_idx: 0
                }),
            "no [Legend-Arms]/Lv.5 host ⇒ {{Hand}}[Main] not offered (Q3764)"
        );
        g.players[0].battle.push(inst(2, &["T-LAHOST"]));
        assert!(
            legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateHandMain {
                    player: 0,
                    hand_idx: 0
                }),
            "eligible host ⇒ offered"
        );
    }

    // {Hand}[Main]: place self under a host, pay 2, grant an opponent Digimon the forced-attack body.
    #[test]
    fn hand_main_places_self_and_grants_forced_attack() {
        let reg = Registry::new(vec![&CARD, &LA_HOST, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(10, &["T-LAHOST"]));
        g.players[0].hand = vec!["EX6-042".into()];
        g.players[1].battle.push(inst(20, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateHandMain {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // activation gate
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10])) // host pick
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![20])), // grant target
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("host");
        assert_eq!(
            host.stack_bottom().map(String::as_str),
            Some("EX6-042"),
            "placed as bottom dv card"
        );
        assert_eq!(c.memory, 3, "paid 2 memory");
        let foe = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 20)
            .expect("foe alive");
        assert!(
            foe.installed()
                .iter()
                .any(|i| i.source == "EX6-042" && i.effect_idx == 2),
            "opponent Digimon gained the forced-attack body"
        );
    }

    // The granted body forces the opponent's Digimon to attack on the opponent's main start (Q3766).
    #[test]
    fn granted_forces_attack_on_opponents_main() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn
        g.phase = Phase::Breeding; // advance lands on Main → fires [Start of Your Main Phase]
        g.turn_count = 3;
        let mut atk = inst(1, &["T-FOE"]);
        atk.installed_mut().push(Installed {
            display_origin: None,
            id: 0,
            granter: None,
            granted_source: None,
            source: "EX6-042".to_string(),
            effect_idx: 2,
            expires: crate::DurationData::UntilNextTurn,
        });
        g.players[1].battle.push(atk);
        // p0 (the user) has no security → the forced player-attack wins for p1.
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert_eq!(
            c.winner(),
            Some(1),
            "forced attack on a 0-security player wins for p1"
        );
    }

    // [Your Turn][OPT]: an effect adds to RaijiLudomon's dv cards → it gains Blocker + Reboot.
    #[test]
    fn under_placed_grants_blocker_and_reboot() {
        // A p0 [Main] driver that places a Digimon under RaijiLudomon (iid 10).
        static PLACER: CardDef = CardDef {
            number: "T-PLACER",
            name: "Placermon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |_ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::PlaceUnderAsDigivolution {
                                source: _ctx.game.test_reference(20),
                                host: _ctx.game.test_reference(10),
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &PLACER, &PLAIN3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.players[0].battle.push(inst(10, &["EX6-042"])); // the carrier (its top → self-keyed)
        g.players[0].battle.push(inst(20, &["T-P3"])); // the source to place under
        g.players[0].battle.push(inst(30, &["T-PLACER"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 30 }), StepResult::Idle);
        let c = e.committed();
        let raiji = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("ライジルドモン");
        assert!(
            raiji
                .buffs()
                .iter()
                .any(|b| matches!(&b.kind, BuffKind::Keyword(Kw::Blocker))),
            "gained Blocker"
        );
        assert!(
            raiji
                .buffs()
                .iter()
                .any(|b| matches!(&b.kind, BuffKind::Keyword(Kw::Reboot))),
            "gained Reboot"
        );
    }

    // Inherited [All Turns][OPT] would-leave: the opponent deletes a HOST carrying RaijiLudomon as a
    // [Legend-Arms] dv card; by trashing that dv card, the host doesn't leave. RaijiLudomon itself is
    // the [Legend-Arms] card trashed (Q3768).
    #[test]
    fn inherited_would_leave_prevents_opponent_deletion_by_trashing_legend_arms_dv() {
        // An opponent Option that deletes 1 of YOUR Digimon (an effect-driven deletion, by p1).
        fn del(ctx: &Ctx) -> RunResult {
            let Some(t) = ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)? else {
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
            colors: &[],
            play_cost: CardNumber::new(0),
            effects: &[Effect::option_use(EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| del(ctx),
            })],
            ..CardDef::EMPTY
        };
        static HOST6: CardDef = CardDef {
            number: "T-H6",
            name: "Host6mon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(6),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(9),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &DELETER, &HOST6]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn — p1's deletion effect
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 40;
        // p0's stack: [RaijiLudomon (a [Legend-Arms] dv card), Host6mon (top)] → the inherited box
        // protects the host. RaijiLudomon itself is the [Legend-Arms] card to trash (Q3768).
        g.players[0].battle.push(inst(1, &["EX6-042", "T-H6"]));
        g.players[1].hand = vec!["T-DEL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])), // p1 deletes the host
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // p0 pays to prevent
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // trash RaijiLudomon
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        let host = c.players[0].battle.iter().find(|i| i.iid == 1);
        assert!(host.is_some(), "the host didn't leave (prevention paid)");
        assert!(
            host.is_some_and(|h| !h.stack().contains(&"EX6-042".to_string())),
            "RaijiLudomon was trashed from the dv cards as the cost (Q3768)"
        );
    }

    // Negative: a deletion caused BY YOUR OWN effect ("other than by your effects") does NOT trigger
    // the inherited prevention.
    #[test]
    fn would_leave_does_not_trigger_on_your_own_effect() {
        fn self_del(ctx: &Ctx) -> RunResult {
            let Some(t) = ctx.pick_digimon(crate::FilterData::your_digimon(), false)? else {
                return Ok(crate::OutcomeData::Nothing);
            };
            Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                iid: ctx.game.test_reference(t),
            }]))
        }
        static SELF_DELETER: CardDef = CardDef {
            number: "T-SDEL",
            name: "SelfDeleter",
            card_type: CardType::Option,
            colors: &[],
            play_cost: CardNumber::new(0),
            effects: &[Effect::option_use(EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| self_del(ctx),
            })],
            ..CardDef::EMPTY
        };
        static HOST6: CardDef = CardDef {
            number: "T-H6",
            name: "Host6mon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(6),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(9),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SELF_DELETER, &HOST6]);
        let mut g = Game::new();
        g.turn = 0; // p0's turn — p0's OWN deletion effect
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX6-042", "T-H6"]));
        g.players[0].hand = vec!["T-SDEL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the host WAS deleted — the inherited prevent must not fire on your own effect"
        );
    }

    // §15-7-2 / Q2006 + Q2002: the controller also has a BT10-084 Tactimon with NO
    // digivolution cards. On the opponent's turn it may take the trash instead, and a redirect onto a
    // bare stack "still resolves, trashing nothing" (Q2002) — so none of the cards the cost asked for
    // are removed, the "by trashing" condition is unmet, and the leave happens after all.
    #[test]
    fn a_tactimon_redirect_onto_a_bare_stack_leaves_the_cost_unmet() {
        fn del3(ctx: &Ctx) -> RunResult {
            let Some(t) = ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)? else {
                return Ok(crate::OutcomeData::Nothing);
            };
            Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                iid: ctx.game.test_reference(t),
            }]))
        }
        static DELETER3: CardDef = CardDef {
            number: "T-DEL",
            name: "Deleter",
            card_type: CardType::Option,
            colors: &[],
            play_cost: CardNumber::new(0),
            effects: &[Effect::option_use(EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| del3(ctx),
            })],
            ..CardDef::EMPTY
        };
        static HOST6B: CardDef = CardDef {
            number: "T-H6",
            name: "Host6mon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(6),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(9),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![
            &CARD,
            &DELETER3,
            &HOST6B,
            &crate::cards::card_bt10_084::CARD,
        ]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX6-042", "T-H6"]));
        g.players[0].battle.push(inst(2, &["BT10-084"])); // bare Tactimon
        g.players[1].hand = vec!["T-DEL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::ChooseReaction { .. } => e.answer_choice(Answer::Number(0)),
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(guard < 25, "the decision loop terminated");
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "§15-7-2: the redirect trashed 0 of 1 ⇒ the cost is unmet ⇒ the host left"
        );
    }

    // §15-7-4: declining the gate pays no memory and leaves this card in hand.
    #[test]
    fn declining_the_hand_main_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &LA_HOST]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(10, &["T-LAHOST"]));
        g.players[0].hand = vec!["EX6-042".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateHandMain {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle); // decline the gate
        let c = e.committed();
        assert_eq!(c.memory, 5, "no cost was paid");
        assert!(
            c.players[0].hand.iter().any(|x| x == "EX6-042"),
            "the card stayed in hand"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .map(|i| i.stack().len()),
            Some(1),
            "nothing was placed under the host"
        );
    }
}
