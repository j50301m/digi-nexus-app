//! BT23-056 WereGarurumon（ワーガルルモン） — Digimon / Black / Lv.5 / DP 7000 / play 7 / Ultimate / Virus /
//!   [Beastkin]/[CS].
//! Digivolve: Black Lv.4: Cost 3. [Special Digivolution Condition] [Digivolve] Lv.4 w/[CS] trait:
//!   Cost 3.
//! [Effect]
//!   ＜Blocker＞
//!   [On Play] [When Digivolving] If you have a Tamer with the [CS] trait, give 1 of your
//!     opponent's Digimon "[Start of Your Main Phase] This Digimon attacks." until their turn ends.
//! [Inherited]
//!   [All Turns] [Once Per Turn] When attack targets change, ＜De-Digivolve 1＞ 1 of your
//!     opponent's Digimon.
//! [Security] (none)
//! Q&A: Q5321 — the forced-attack body CAN be given to an "unaffected by effects" Digimon, but if
//!   it is still unaffected at the trigger timing the gained effect won't trigger.
//!
//! References: Q2207, Q2208, Q5326, Q5329, §12-1-1.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt23_056::DEDIGI_PICK;
use crate::decision::prompt::catalog::bt23_056::GRANT_TARGET;

/// "If you have a Tamer with the [CS] trait" — a battle-area Tamer top of yours.
fn has_cs_tamer(ctx: &Ctx) -> bool {
    ctx.game.battle(ctx.controller).any(|i| {
        top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| {
            d.is_tamer() && crate::card_query::catalog::bt23_056::TRAIT_EXACT_1.matches(&d)
        })
    })
}

/// `[On Play]`/`[When Digivolving]`: with a [CS] Tamer, give 1 opponent Digimon the forced-attack
/// body until their turn ends.
fn grant_forced_attack(ctx: &Ctx) -> RunResult {
    if !has_cs_tamer(ctx) {
        return Ok(Outcome::Nothing);
    }
    let Some(t) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &GRANT_TARGET)? else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::GrantEffect {
        targets: vec![t],
        source: "BT23-056".to_string(),
        effect_idx: 1, // the granted "This Digimon attacks" body below
        expires: until_their_turn_end(ctx),
    }]))
}

/// GRANTED body (`ActiveAt::Granted`, `When::StartOf(Main)`): the host Digimon attacks at the
/// start of its controller's main phase (the ST15-16/BT16-058 forced-attack idiom).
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

/// Inherited `[All Turns][OPT]` `When::TargetSwitched`: ＜De-Digivolve 1＞ 1 opponent Digimon.
fn inherited_target_switched(ctx: &Ctx) -> RunResult {
    let Event::TargetSwitched { .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Some(t) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIGI_PICK)? else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::DeDigivolve { iid: t, max: 1 }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT23-056",
    name: "ワーガルルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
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
        // [Special Digivolution Condition] Lv.4 w/[CS] trait: Cost 3.
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["CS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::BEASTKIN, crate::TypeTrait::CS],
    properties: &[Property::Blocker],
    effect_texts: &[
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
                "[All Turns] [Once Per Turn] When attack targets change, ＜De-Digivolve 1＞ 1 of your opponent's Digimon.",
                "【お互いのターン】[ターンに1回]アタックの対象が変更されたとき、相手のデジモン1体を≪退化1≫。",
                "【雙方回合】［每回合1次］攻擊對象變更時，將對方1隻數碼寶貝《退化1》。",
                "【双方的回合】[每回合1次]当攻击对象被变更时，将对方的1只数码宝贝《退化1》。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] If you have a Tamer with the [CS] trait, give 1 of your opponent's Digimon \"[Start of Your Main Phase] This Digimon attacks.\" until their turn ends.",
                "【登場時】【進化時】特徴に「CS」を持つ自分のテイマーがいるなら、相手のターン終了まで、相手のデジモン1体に「【自分のメインフェイズ開始時】このデジモンでアタックする。」の効果を与える。",
                "【登場時】【進化時】若場上存在我方擁有「CS」特徵的馴獸師，在對方回合結束前，造成對方1隻數碼寶貝「【我方主要階段開始時】使用此數碼寶貝進行攻擊。」的效果。",
                "【登场时】【进化时】若我方场上存在拥有“CS”特征的驯兽师，则直到对方的回合结束为止，给与对方的1只数码宝贝“【我方的主要阶段开始时】用此数码宝贝进行攻击。”效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "granted-1",
            registrations: &[1],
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
                run: |ctx| grant_forced_attack(ctx),
            },
        ),
        // effect_idx 1 = the GRANTED forced-attack body (ActiveAt::Granted keeps it out of the
        // printed sweeps; fires only once installed onto an opponent Digimon).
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
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| grant_forced_attack(ctx),
            },
        ),
        Effect::new(
            When::TargetSwitched,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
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

    static CS_TAMER: CardDef = CardDef {
        number: "T-CST",
        name: "CsTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::CS],
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A friendly attacker — DP 1000 so the blocker SURVIVES the block battle regardless of
    // whether the ＜De-Digivolve 1＞ pending resolves before or after the battle math (the
    // de-formed 2000-DP top still beats 1000).
    static FRIEND_ATK: CardDef = CardDef {
        number: "T-FA",
        name: "FriendAtk",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // An opponent ＜Blocker＞ carrying a digivolution card (the ＜De-Digivolve 1＞ target).
    static BLOCKER: CardDef = CardDef {
        number: "T-BLK",
        name: "Blkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        properties: &[Property::Blocker],
        ..CardDef::EMPTY
    };
    static UNDER: CardDef = CardDef {
        number: "T-UND",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 50;
        g
    }

    // [On Play] with a [CS] Tamer: the opponent Digimon receives the granted forced-attack body.
    #[test]
    fn on_play_with_cs_tamer_grants_forced_attack() {
        let reg = Registry::new(vec![&CARD, &CS_TAMER, &OPP]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-CST"]));
        g.players[0].hand = vec!["BT23-056".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(options.contains(&10));
                    e.answer_choice(Answer::Iids(vec![10]))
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
            .find(|i| i.iid == 10)
            .expect("opp present");
        assert!(
            opp.installed()
                .iter()
                .any(|ins| ins.source == "BT23-056" && ins.effect_idx == 1),
            "the forced-attack box was granted to the opponent Digimon"
        );
    }

    // [When Digivolving] with a [CS] Tamer: the identical grant, driven via Action::Digivolve.
    #[test]
    fn when_digivolving_with_cs_tamer_grants_forced_attack() {
        static SRC4: CardDef = CardDef {
            number: "T-SRC4",
            name: "Src4mon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC4, &CS_TAMER, &OPP]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-SRC4"]));
        g.players[0].battle.push(inst(2, &["T-CST"]));
        g.players[0].hand = vec!["BT23-056".into()];
        g.players[0].deck = vec!["T-SRC4".into(); 2]; // §8-1-3 digivolve draw
        g.players[1].battle.push(inst(10, &["T-OPP"]));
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
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("opp present");
        assert!(
            opp.installed()
                .iter()
                .any(|ins| ins.source == "BT23-056" && ins.effect_idx == 1),
            "digivolving granted the forced-attack box to the opponent Digimon"
        );
    }

    // effect_idx 1 (ActiveAt::Granted, StartOf(Main)): a Digimon carrying the granted body attacks
    // at the start of its controller's main phase.
    #[test]
    fn granted_body_forces_attack_at_start_of_main() {
        let reg = Registry::new(vec![&CARD, &OPP, &UNDER]);
        let mut g = Game::new();
        g.turn = 1; // the granted body's controller's turn
        g.phase = Phase::Breeding; // AdvancePhase → Main fires StartOf(Main)
        g.turn_count = 5; // odd parity matches turn 1
        g.next_iid = 40;
        let mut carrier = inst(1, &["T-OPP"]); // 4000 DP attacker
        carrier.installed_mut().push(Installed {
            display_origin: None,
            id: 0,
            source: "BT23-056".to_string(),
            effect_idx: 1,
            expires: crate::DurationData::Permanent,
            granter: None,
            granted_source: None,
        });
        g.players[1].battle.push(carrier);
        g.players[0].security = vec!["T-UND".into()]; // 2000 DP — the attacker survives (and suspends)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[1]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the granted body forced the carrier to attack (suspended as part of attacking)"
        );
    }

    // Without a [CS] Tamer the whole box is skipped.
    #[test]
    fn on_play_without_cs_tamer_skips_grant() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = base();
        g.players[0].hand = vec!["BT23-056".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("opp present");
        assert!(
            !opp.installed().iter().any(|ins| ins.source == "BT23-056"),
            "no grant without a [CS] Tamer"
        );
    }

    // Inherited [All Turns][OPT]: a block switches the attack target → ＜De-Digivolve 1＞ the
    // picked opponent Digimon (its top digivolution card is trashed).
    #[test]
    fn inherited_dedigivolves_on_target_switch() {
        let reg = Registry::new(vec![&CARD, &FRIEND_ATK, &BLOCKER, &UNDER]);
        let mut g = base();
        g.turn_count = 6;
        g.players[0].battle.push(inst(1, &["BT23-056", "T-FA"])); // buried carrier
        g.players[0].battle.push(inst(2, &["T-FA"])); // the attacker, will be blocked
        g.players[1].battle.push(inst(10, &["T-UND", "T-BLK"])); // ＜Blocker＞ with an under-card
        let mut e = Engine::new(g, &reg);
        let _ = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        let mut r = e.answer_choice(Answer::Iids(vec![10])); // declare the block → target switch
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        let blk = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("blocker present");
        assert_eq!(
            blk.stack().len(),
            1,
            "＜De-Digivolve 1＞ trashed the top digivolution card"
        );
        assert!(
            c.players[1].trash.iter().any(|x| x == "T-BLK"),
            "the trashed top card is in the trash"
        );
    }
}
