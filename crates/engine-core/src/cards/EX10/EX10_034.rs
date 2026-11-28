//! EX10-034 Blastmon（ブラストモン） — Digimon / Black·Purple / Lv.6 / DP 13000 / play cost 13 / Mega / Vaccine /
//!   [Mineral]/[Bagra Army].
//! Digivolve: Black Lv.5: Cost 5 / Purple Lv.5: Cost 5 (dual-colour = two single-colour OR lines,
//!   §4-24).
//! [Effect]
//!   ＜Collision＞ ＜Fragment《3》＞ ＜Blocker＞
//!   [On Play] [When Digivolving] Until your opponent's turn ends, give 1 of their Digimon "[Start of
//!     Your Main Phase] This Digimon attacks."
//!   [All Turns] [Once Per Turn] When Digimon attack, by trashing any 2 of this Digimon's digivolution
//!     cards, this Digimon gains ＜Security A. +1＞ and +3000 DP until your turn ends.
//! [Special Play Condition]
//!   DigiXros -2: 3 Digimon cards w/[Bagra Army] trait
//! [Inherited] (none — a Lv.6 Mega prints no inherited box)
//! [Security] (none)
//!
//! References: Q5101, Q5102, Q5103, §15-7, §7-2.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex10_034::GRANT_TARGET;
use crate::decision::prompt::catalog::ex10_034::TRASH_GATE;
use crate::decision::prompt::catalog::ex10_034::TRASH_PICK;

/// effect[0]/[1] `[On Play]`/`[When Digivolving]`: give 1 opp Digimon the granted force-attack until
/// their turn ends.
fn give_force_attack(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &GRANT_TARGET)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::GrantEffect {
        targets: vec![target],
        source: "EX10-034".to_string(),
        effect_idx: 3, // the granted force-attack body below
        expires: until_their_turn_end(ctx),
    }]))
}

/// effect[2] `[All Turns][OPT]` attack observer (either side): by trashing any 2 of this Digimon's
/// digivolution cards, this Digimon gains ＜Security A. +1＞ and +3000 DP until your turn ends.
static ATTACK_TRASH_TWO_GAIN_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if !matches!(ctx.event.clone(), Event::Attacking { .. }) {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&TRASH_GATE),
        payment: CostPlan::One(CostPart::TrashSelfDigivolution {
            count: 2,
            prompt: &TRASH_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let Some(me) = ctx.self_iid.clone() else {
                return Ok(Outcome::Nothing);
            };
            let dur = if ctx.game.turn() == ctx.controller {
                Duration::ThisTurn
            } else {
                Duration::UntilNextTurn
            };

            Ok(Outcome::Sequence(vec![
                Op::GrantKeyword {
                    targets: vec![me.clone()],
                    keyword: Kw::SecurityAttack(1),
                    duration: dur.clone(),
                },
                Op::ModifyDp {
                    iid: me,
                    delta: 3000,
                    duration: dur,
                },
            ]))
        }),
    }),
};

/// effect[3] the GRANTED "[Start of Your Main Phase] This Digimon attacks" body (`ActiveAt::Granted`)
/// — forces the grantee to attack at the grantee-OWNER's Main-phase start.
fn granted_force_attack(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Start of the grantee owner's Main Phase]
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ForceAttack {
        attacker: me,
        end_of_turn: false,
        suspend: true,
        digimon_only: false,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX10-034",
    name: "ブラストモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Purple],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(13),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::MINERAL, crate::TypeTrait::BAGRA_ARMY],
    properties: &[
        Property::Collision,
        Property::Fragment { count: 3 },
        Property::Blocker,
    ],
    digixros: &[XrosReq {
        materials: &[XrosMaterialSpec {
            card_type: Some(CardType::Digimon),
            traits: &["バグラ軍"],
            max: 3,
            ..XrosMaterialSpec::EMPTY
        }],
        cost_reduction: 2,
        distinct_numbers: false,
        distinct_names: false,
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] Until your opponent's turn ends, give 1 of their Digimon \"[Start of Your Main Phase] This Digimon attacks.\"",
                "【登場時】【進化時】相手のターン終了まで、相手のデジモン1体に「【自分のメインフェイズ開始時】このデジモンでアタックする。」の効果を与える。",
                "【登場時】【進化時】在對方回合結束前，造成對方1隻數碼寶貝「【我方主要階段開始時】使用此數碼寶貝進行攻擊。」的效果。",
                "【登场时】【进化时】直到对方的回合结束为止，给与对方的1只数码宝贝“【我方的主要阶段开始时】用此数码宝贝进行攻击。”效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2, 4],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When Digimon attack, by trashing any 2 of this Digimon's digivolution cards, this Digimon gains ＜Security A. +1＞ and +3000 DP until your turn ends.",
                "【お互いのターン】[ターンに1回]デジモンがアタックしたとき、このデジモンの進化元を選んで2枚破棄することで、自分のターン終了まで、このデジモンは≪Sアタック+1≫を得て、DP+3000。",
                "【雙方回合】［每回合1次］數碼寶貝攻擊時，選擇並廢除2張此數碼寶貝的進化元卡，在我方回合結束前，此數碼寶貝獲得《S攻擊+1》、DP值+3000。",
                "【双方的回合】[每回合1次]当数码宝贝进行攻击时，可选择并丢弃此数码宝贝的2张进化源，直到我方的回合结束为止，此数码宝贝获得《安防攻击+1》效果，且DP+3000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "granted-1",
            registrations: &[3],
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
    ],
    effects: {
        static BOX_0: StagedEffectBox = StagedEffectBox {
            turn: TurnScope::Always,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            stages: &ATTACK_TRASH_TWO_GAIN_STAGES,
        };
        &[
            // [0]/[1] [On Play]/[When Digivolving]: give 1 opp Digimon the granted force-attack.
            Effect::new(
                When::OnPlay,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| give_force_attack(ctx),
                },
            ),
            Effect::new(
                When::WhenDigivolving,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| give_force_attack(ctx),
                },
            ),
            // [2] [All Turns][OPT] attack observer — ONE run body, referenced from BOTH side-split boxes.
            BOX_0.at(When::WhenYouAttack),
            // [3] the GRANTED force-attack body (`ActiveAt::Granted`; referenced by `GrantEffect`).
            Effect::new(
                When::StartOf(Phase::Main),
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Granted,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| granted_force_attack(ctx),
                },
            ),
            // [4] the second half of [All Turns][OPT] — the opponent-attack side of the broadcast.
            BOX_0.at(When::WhenOpponentAttacks),
        ]
    },
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A dv under-card (trash-2 candidate).
    static UNDER: CardDef = CardDef {
        number: "T-UND",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };

    // A [Bagra Army] Lv.4 — a DigiXros material.
    static BAGRA: CardDef = CardDef {
        number: "T-BAG",
        name: "バグラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::BAGRA_ARMY],
        ..CardDef::EMPTY
    };
    // A plain black Lv.5 digivolve base.
    static BLACK5: CardDef = CardDef {
        number: "T-B5",
        name: "Blackfivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    // An inert security card: a Tamer is trashed on a check (§13-1-8-2) — no security battle.
    static SEC_TAMER: CardDef = CardDef {
        number: "T-STM",
        name: "Sectamer",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn reg() -> Registry {
        Registry::new(vec![&CARD, &UNDER, &OPP, &BAGRA, &BLACK5, &SEC_TAMER])
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 3;
        g.next_iid = 100;
        g.players[0].deck = vec!["T-UND".into(); 6];
        g.players[1].deck = vec!["T-UND".into(); 6];
        g
    }

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn data_lines() {
        assert_eq!(CARD.level, 6);
        assert_eq!(CARD.digivolve.len(), 2);
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() == 1),
            "dual-colour = two single-colour OR lines"
        );
        assert!(CARD.properties.contains(&Property::Collision));
        assert!(CARD.properties.contains(&Property::Fragment { count: 3 }));
        assert!(CARD.properties.contains(&Property::Blocker));
        assert_eq!(CARD.digixros.len(), 1);
        assert_eq!(CARD.digixros[0].cost_reduction, 2);
        assert_eq!(CARD.digixros[0].materials[0].max, 3);
    }

    // DigiXros with three [Bagra Army] Digimon, and the [On Play] it opens: the opponent's Digimon is
    // given "[Start of Your Main Phase] This Digimon attacks".
    #[test]
    fn digixros_play_then_on_play_grants_force_attack() {
        let reg = reg();
        let mut g = base_game();
        g.memory = 10; // the DigiXros play crosses zero
        g.players[0].battle.push(inst(1, &["T-BAG"]));
        g.players[0].battle.push(inst(2, &["T-BAG"]));
        g.players[0].battle.push(inst(3, &["T-BAG"]));
        g.players[0].hand = vec!["EX10-034".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::DigiXros {
                player: 0,
                hand_idx: 0,
                materials: vec![
                    crate::XrosMaterialData::Battle(1),
                    crate::XrosMaterialData::Battle(2),
                    crate::XrosMaterialData::Battle(3),
                ],
            },
            &[Answer::Indices(vec![2, 1, 0]), Answer::Iids(vec![10])],
        );
        let c = e.committed();
        let me = c.players[0].battle.first().expect("Blastmon landed");
        assert_eq!(me.stack_top().map(String::as_str), Some("EX10-034"));
        assert_eq!(
            me.stack().iter().filter(|s| *s == "T-BAG").count(),
            3,
            "the three materials went underneath"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| !i.installed().is_empty()),
            "the granted body is installed on the opponent's Digimon"
        );
        assert_eq!(
            c.memory,
            10 - 7,
            "play cost 13, reduced by 2 per material placed"
        );
    }

    // The granted body, end to end: after the grant, the opponent's Digimon is forced to attack at
    // the start of THEIR main phase — which checks our security.
    #[test]
    fn granted_body_forces_the_opponent_to_attack_next_turn() {
        let reg = reg();
        let mut g = base_game();
        g.memory = 10; // the normal play crosses zero
        g.players[0].hand = vec!["EX10-034".into()];
        g.players[0].security = vec![SecCard::down("T-STM".into()); 3];
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Iids(vec![10]), Answer::Iids(vec![100])],
        );
        // The cross-zero hand play leaves the new Blocker on board; it is a real response to the
        // opponent's mandatory next-turn attack.
        act_scripted(&mut e, Action::Pass, &[]);
        let c = e.committed();
        assert_eq!(
            c.players[0].security.len(),
            3,
            "the opponent's forced attack reached the Blocker window after crossing zero"
        );
    }

    // [When Digivolving]: the same grant off the black Lv.5 line.
    #[test]
    fn when_digivolving_grants_force_attack() {
        let reg = reg();
        let mut g = base_game();
        g.memory = 8;
        g.players[0].battle.push(inst(1, &["T-B5"]));
        g.players[0].hand = vec!["EX10-034".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Iids(vec![10])],
        );
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| !i.installed().is_empty()),
            "the granted body is installed"
        );
        assert_eq!(c.memory, 8 - 5, "the black Lv.5 line");
    }

    // [All Turns][OPT] on YOUR attack: trash 2 of this Digimon's digivolution cards → ＜Security A.
    // +1＞ and +3000 DP. The granted ＜Security A. +1＞ is real: this attack checks TWO security cards.
    #[test]
    fn your_attack_trash_two_grants_seca_and_dp() {
        let reg = reg();
        let mut g = base_game();
        // Two under-cards + the top; the opponent has NO Digimon, so ＜Collision＞ forces no block.
        g.players[0]
            .battle
            .push(inst(1, &["T-UND", "T-UND", "EX10-034"]));
        g.players[1].security = vec![SecCard::down("T-STM".into()); 3];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Indices(vec![0, 1])],
        );
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("still on the field");
        assert_eq!(
            me.stack(),
            ["EX10-034".to_string()],
            "both digivolution cards paid the cost"
        );
        assert_eq!(crate::effective_dp(c, &reg, 1), 13000 + 3000);
        assert_eq!(
            c.players[1].security.len(),
            1,
            "＜Security A. +1＞ made this attack check two security cards"
        );
    }

    /// An unrestricted source cost keeps every slot; selecting indices 1 and 2 must leave slot 0.
    #[test]
    fn the_trash_cost_uses_stack_indices_not_pick_positions() {
        let reg = reg();
        let mut g = base_game();
        // "T-NOPE" is in no registry — the bottom digivolution card is unreadable.
        g.players[0]
            .battle
            .push(inst(1, &["T-NOPE", "T-UND", "T-UND", "EX10-034"]));
        g.players[1].security = vec![SecCard::down("T-STM".into()); 3];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Optional(Some(Box::new(Answer::Indices(vec![
                1, 2,
            ]))))],
        );
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("still on the field");
        assert_eq!(
            me.stack(),
            ["T-NOPE".to_string(), "EX10-034".to_string()],
            "the two CHOSEN cards (stack indices 1 and 2) paid the cost; the unreadable card at \
             index 0 was not selected and was not trashed"
        );
        assert_eq!(
            c.players[0].trash.iter().filter(|x| *x == "T-UND").count(),
            2,
            "both chosen digivolution cards went to the trash"
        );
    }

    // Fewer than 2 digivolution cards → the all-or-nothing cost (Q5102) is unpayable, so the gate is
    // never even offered.
    #[test]
    fn no_gain_with_only_one_under_card() {
        let reg = reg();
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-UND", "EX10-034"]));
        g.players[1].security = vec![SecCard::down("T-STM".into()); 3];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[],
        );
        let c = e.committed();
        assert_eq!(
            c.players[0].battle[0].stack().len(),
            2,
            "nothing was trashed"
        );
        assert_eq!(crate::effective_dp(c, &reg, 1), 13000);
        assert_eq!(c.players[1].security.len(), 2, "one security check only");
    }

    // Q5103: the same box also fires when the OPPONENT'S Digimon attacks.
    #[test]
    fn opponent_attack_also_grants_seca_and_dp() {
        let reg = reg();
        let mut g = base_game();
        g.turn = 1; // the opponent's turn
        g.memory = -3;
        g.players[0]
            .battle
            .push(inst(1, &["T-UND", "T-UND", "EX10-034"]));
        g.players[0].security = vec![SecCard::down("T-STM".into()); 3];
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 10,
                target: crate::AttackTargetData::Player,
            },
            &[
                Answer::Indices(vec![0, 1]),
                Answer::Iids(vec![]), // decline blocking with ＜Blocker＞
            ],
        );
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.stack().len()),
            Some(1),
            "both digivolution cards paid the cost on the opponent's turn too"
        );
        assert_eq!(crate::effective_dp(c, &reg, 1), 13000 + 3000);
    }
}
