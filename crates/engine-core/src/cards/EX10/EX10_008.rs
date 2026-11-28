//! EX10-008 MetalGreymon（メタルグレイモン） — Digimon / Red·Black / Lv.5 / DP 7000 / play 7 / Ultimate / Virus / [Cyborg].
//! Digivolve: Red·Black Lv.4: Cost 4 (§4-24 two single-colour OR lines).
//! [Effect]
//!   [Special Digivolution Condition] [Digivolve] Lv.4 w/[Greymon] in name: Cost 3.
//!   ＜Reboot＞
//!   [On Play] [When Digivolving] Give 1 of your opponent's Digimon ＜Collision＞ and "[Start of Your
//!     Main Phase] This Digimon attacks." until their turn ends.
//! [Inherited]
//!   [Opponent's Turn] [Once Per Turn] When attack targets change, if this Digimon has [Greymon] in
//!     its name, trash your opponent's top security card.
//! [Security] (none)
//!
//! References: Q2210, Q5014, Q5015, §15-15-5.

use crate::card_query::catalog::ex10_008 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex10_008::TARGET_PICK;

/// `[On Play]`/`[When Digivolving]`: give 1 opponent Digimon ＜Collision＞ + the granted force-attack,
/// both until the opponent's turn ends. Mandatory (no "you may"); no opponent Digimon ⇒ no-op.
fn on_play_grant(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &TARGET_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    let dur = until_their_turn_end(ctx);
    Ok(Outcome::Sequence(vec![
        Op::GrantKeyword {
            targets: vec![target.clone()],
            keyword: Kw::Collision,
            duration: dur.clone(),
        },
        Op::GrantEffect {
            targets: vec![target],
            source: "EX10-008".to_string(),
            effect_idx: 2, // the granted force-attack body below
            expires: dur,
        },
    ]))
}

/// The GRANTED "[Start of Your Main Phase] This Digimon attacks" body (`ActiveAt::Granted`). Fires on
/// the grantee-OWNER's Main-phase start; forces the grantee to attack.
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

/// inherited `[Opponent's Turn][Once Per Turn]` `When::TargetSwitched`: ANY attack's target is
/// switched on the OPPONENT's turn, and the carrier has [Greymon] in its name → trash the opponent's
/// top security card.
fn inherited_target_switched(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if ctx.game.turn() == ctx.controller {
        return Ok(Outcome::Nothing); // [Opponent's Turn]
    }
    // Q2210 (BT12-070, the same 「アタックの対象が変更されたとき」 trigger clause): ANY attack's
    // target switch fires this, including one made by another of your Digimon or by the opponent's.
    // The printed clause carries no 「このデジモンの」, so the event is NOT keyed to the carrier;
    // 「このデジモンが名称に「グレイモン」を含むなら」 is a separate condition on the carrier's NAME,
    // and [Once Per Turn] is what limits the box.
    let Event::TargetSwitched { .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "if this Digimon has [Greymon] in its name" — read the carrier's effective (field) name.
    if !ctx.matches_name(&me, &query::NAME_CONTAINS_GREYMON) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::TrashSecurityTop {
        player: 1 - ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX10-008",
    name: "メタルグレイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Black],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        // §4-24: the printed Red·Black Lv.4 line = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Red],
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
        // [Special Digivolution Condition] Lv.4 w/[Greymon] in name: Cost 3 (name-line, no colour).
        DigivolveReq {
            level: Some(4),
            cost: 3,
            name: Some("グレイモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::CYBORG],
    properties: &[Property::Reboot],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[3],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Opponent's Turn] [Once Per Turn]",
                "【相手のターン】[ターンに1回]",
                "【對方回合】［每回合1次］",
                "【对方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Opponent's Turn] [Once Per Turn] When attack targets change, if this Digimon has [Greymon] in its name, trash your opponent's top security card.",
                "【相手のターン】[ターンに1回]アタックの対象が変更されたとき、このデジモンが名称に「グレイモン」を含むなら、相手のセキュリティを上から1枚破棄する。",
                "【對方回合】［每回合1次］攻擊對象變更時，若此數碼寶貝的名稱包含「暴龍獸」，從對方安全區最上面廢除1張卡片。",
                "【对方的回合】[每回合1次]当攻击对象被变更时，若此数码宝贝的名称中包含“暴龙兽”，则丢弃对方安防区最上方的1张卡牌。",
            ),
        },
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
                "[On Play] [When Digivolving] Give 1 of your opponent's Digimon ＜Collision＞ and \"[Start of Your Main Phase] This Digimon attacks.\" until their turn ends.",
                "【登場時】【進化時】相手のターン終了まで、相手のデジモン1体に≪衝突≫と「【自分のメインフェイズ開始時】このデジモンでアタックする。」の効果を与える。",
                "【登場時】【進化時】在對方回合結束前，造成對方1隻數碼寶貝《衝突》和「【我方主要階段開始時】使用此數碼寶貝進行攻擊。」的效果。",
                "【登场时】【进化时】直到对方的回合结束为止，给与对方的1只数码宝贝《冲突》和“【我方的主要阶段开始时】用此数码宝贝进行攻击。”效果。",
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
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_grant(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_grant(ctx),
            },
        ),
        // index 2 — the GRANTED force-attack body (`ActiveAt::Granted`).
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
        Effect::new(
            When::TargetSwitched,
            EffectBox {
                turn: TurnScope::OpponentTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1, // [Once Per Turn]
                condition: None,
                run: |ctx| inherited_target_switched(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A Lv.4 [Greymon]-name source (the SDC cost-3 line accepts it).
    static GREYMON4: CardDef = CardDef {
        number: "T-GREY4",
        name: "グレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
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
    // A carrier top WITHOUT [Greymon] in name — the inherited box's name-gate should reject it.
    static NOT_GREY: CardDef = CardDef {
        number: "T-NOTG",
        name: "ムゲンドラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn data_lines() {
        assert_eq!(CARD.level, 5);
        assert_eq!(CARD.colors, &[Color::Red, Color::Black]);
        assert!(CARD.properties.contains(&Property::Reboot));
        assert_eq!(CARD.digivolve.len(), 3);
        assert!(
            CARD.digivolve[..2].iter().all(|r| r.colors.len() == 1),
            "dual-colour = single-colour OR lines"
        );
        assert_eq!(CARD.digivolve[2].name, Some("グレイモン"));
        assert_eq!(CARD.digivolve[2].cost, 3);
    }

    // [When Digivolving]: digivolve MetalGreymon → give an opponent Digimon ＜Collision＞ + the granted
    // force-attack body.
    #[test]
    fn on_dig_grants_collision_and_force_attack() {
        let reg = Registry::new(vec![&CARD, &GREYMON4, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["T-GREY4"])); // Lv.4 [Greymon] source (cost 3)
        g.players[0].hand = vec!["EX10-008".into()];
        g.players[0].deck = vec!["T-OPP".into(); 3];
        g.players[1].battle.push(inst(2, &["T-OPP"]));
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
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                // The SDC Lv.4 [Greymon]:3 line vs the printed line → a cost/mode choice.
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            crate::has_keyword(c, &reg, 2, Property::Collision),
            "opponent gained ＜Collision＞"
        );
        // Resolve the installed index back through the CardDef rather than asserting a bare number:
        // a bare `effect_idx == N` pins whatever the grant happens to point at, so an off-by-one
        // that installs a different box (the inherited one) still "passes".
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| i.installed().iter().any(|x| x.source == "EX10-008"
                    && CARD
                        .effects
                        .get(x.effect_idx)
                        .is_some_and(|e| e.active_at == ActiveAt::Granted
                            && e.when == When::StartOf(Phase::Main)))),
            "the granted force-attack body — not another box — was installed"
        );
    }

    // The granted body end to end: after the grant, the opponent's Digimon is forced to attack at the
    // start of THEIR main phase, which checks our security. Regression for the grant pointing one
    // index too high: it installed the inherited `When::TargetSwitched` box, so nothing ever attacked.
    #[test]
    fn granted_body_forces_the_opponent_to_attack_next_turn() {
        let reg = Registry::new(vec![&CARD, &OPP, &SEC_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 7; // play cost 7
        g.next_iid = 100;
        g.players[0].deck = vec!["T-OPP".into(); 6];
        g.players[1].deck = vec!["T-OPP".into(); 6];
        g.players[0].hand = vec!["EX10-008".into()];
        // A Tamer security card is trashed on the check (§13-1-8-2) — no security battle to answer.
        g.players[0].security = vec![SecCard::down("T-STM".into()); 3];
        g.players[1].battle.push(inst(2, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Iids(vec![2])],
        );
        // The forced attack opens a §12 block window that the granted ＜Collision＞ makes MANDATORY
        // (§16-30), so MetalGreymon itself must block — the pause is that forced block.
        act_scripted(&mut e, Action::Pass, &[Answer::Iids(vec![100])]);
        let c = e.committed();
        assert!(
            c.players[1].battle.is_empty() && c.players[1].trash == ["T-OPP"],
            "they were forced to attack and died on the forced block (7000 vs 5000)"
        );
        assert_eq!(
            c.players[0].security.len(),
            3,
            "blocked, so the attack never reached our security"
        );
    }

    // Pure-run of the inherited box's two gates: on the opponent's turn (relative to the carrier
    // owner) with a [Greymon]-name top it trashes opp security; a non-[Greymon] top or the
    // carrier-owner's own turn does not. (The attacker identity is deliberately NOT a gate — see
    // `inherited_fires_on_a_switch_of_someone_elses_attack` for that half.)
    #[test]
    fn inherited_box_gates_greymon_name_and_opponent_turn() {
        let reg = Registry::new(vec![&CARD, &GREYMON4, &NOT_GREY]);
        let mut g = Game::new();
        g.turn = 1; // controller (p0) is on their OPPONENT's turn
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["EX10-008", "T-GREY4"])); // [Greymon]-name top
        g.players[0].battle.push(inst(4, &["EX10-008", "T-NOTG"])); // non-[Greymon] top
        g.players[1].security = vec!["T-GREY4".into()];
        // [Greymon] carrier (iid 1) as the switched attacker → trash opp top security.
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX10-008".into()),
            0,
            crate::LiveEvent::TargetSwitched { attacker: 1 },
            When::TargetSwitched,
            None,
            None,
            None,
            &[],
            0,
        );
        match inherited_target_switched(&ctx).expect("no pause") {
            crate::OutcomeData::Sequence(ops) => assert!(
                ops.iter()
                    .any(|o| matches!(o, crate::OpData::TrashSecurityTop { player: 1, n: 1 })),
                "a [Greymon]-name carrier trashes opp top security, got {ops:?}"
            ),
            other => panic!("expected ops, got {other:?}"),
        }
        // Non-[Greymon] carrier (iid 4) → no-op.
        let ctx2 = Ctx::test_new(
            &g,
            &reg,
            Some(4),
            Some("EX10-008".into()),
            0,
            crate::LiveEvent::TargetSwitched { attacker: 4 },
            When::TargetSwitched,
            None,
            None,
            None,
            &[],
            0,
        );
        assert!(
            matches!(
                inherited_target_switched(&ctx2).expect("no pause"),
                crate::OutcomeData::Nothing
            ),
            "a non-[Greymon] carrier does not trash"
        );
        // Your turn (g.turn == controller) → no-op even for the [Greymon] carrier.
        let mut g2 = g.clone();
        g2.turn = 0;
        let ctx3 = Ctx::test_new(
            &g2,
            &reg,
            Some(1),
            Some("EX10-008".into()),
            0,
            crate::LiveEvent::TargetSwitched { attacker: 1 },
            When::TargetSwitched,
            None,
            None,
            None,
            &[],
            0,
        );
        assert!(
            matches!(
                inherited_target_switched(&ctx3).expect("no pause"),
                crate::OutcomeData::Nothing
            ),
            "the [Opponent's Turn] gate blocks it on your own turn"
        );
    }

    // box #3 inherited [Opponent's Turn][OPT] (REAL drive): the switched attack belongs to the
    // OPPONENT, not to the carrier. Q2210 rules that the same 「アタックの対象が変更されたとき」
    // clause activates on an attack made by another Digimon, so keying the event to the carrier
    // (`attacker == self_iid`) makes the box reachable only via ＜Blitz＞ and silently wrong here.
    // A ＜Blocker＞ block-in is a real §12-1-1 target switch.
    #[test]
    fn inherited_fires_on_a_switch_of_someone_elses_attack() {
        static BLOCKER: CardDef = CardDef {
            number: "T-BLK",
            name: "Blockmon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(4),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(4),
            properties: &[Property::Blocker],
            ..CardDef::EMPTY
        };
        static ATTACKER: CardDef = CardDef {
            number: "T-ATK",
            name: "Atkmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &GREYMON4, &BLOCKER, &ATTACKER, &SEC_TAMER]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn → [Opponent's Turn] for p0's carrier
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -5; // p1 side (the attacker's own turn)
        g.next_iid = 60;
        // p0's carrier: MetalGreymon (the inherited slot) under a [Greymon]-named top. It neither
        // attacks nor blocks — the only way it can act is this broadcast box.
        g.players[0].battle.push(inst(1, &["EX10-008", "T-GREY4"]));
        g.players[0].battle.push(inst(2, &["T-BLK"])); // the blocker that causes the switch
        g.players[1].battle.push(inst(10, &["T-ATK"])); // the OPPONENT's attacker
        g.players[0].security = vec![SecCard::down("T-STM".into()); 2];
        g.players[1].security = vec![SecCard::down("T-STM".into()); 2];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 10,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Iids(vec![2])], // p0 blocks with T-BLK → §12-1-1 target switch
        );
        let c = e.committed();
        assert_eq!(
            c.players[1].security.len(),
            1,
            "the carrier's owner's OPPONENT (p1) lost their top security card to box #3"
        );
        assert_eq!(
            c.players[0].security.len(),
            2,
            "the block kept the attack away from p0's own security"
        );
    }
}
