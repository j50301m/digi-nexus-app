//! EX7-034 GrandGalemon（グランゲイルモン） — Green Digimon, Lv.5, DP 7000, play cost 7, Ultimate, Data,
//!   [Bird Dragon]/[Vortex Warriors]/[LIBERATOR].
//! Digivolve: Green Lv.4: Cost 3.
//! [Effect]
//!   ＜Vortex＞ (At the end of your turn, this Digimon may attack an opponent's Digimon. With this
//!     effect, it can attack the turn it was played.)
//!   [When Digivolving] You may suspend 1 Digimon. If this effect suspended your Digimon, this Digimon
//!     isn't affected by the effects of your opponent's Digimon until the end of their turn.
//! [Inherited]
//!   [Your Turn] [Once Per Turn] When this Digimon attacks your opponent's Digimon, this Digimon may
//!     unsuspend.
//! [Security] (none)
//!
//! References: §1-3-3, §16-33.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex7_034::SUSPEND_GATE;
use crate::decision::prompt::catalog::ex7_034::SUSPEND_PICK;
use crate::decision::prompt::catalog::ex7_034::UNSUSPEND_GATE;

/// `[When Digivolving]`: you may suspend 1 Digimon (either side); if it suspended YOUR Digimon, THIS
/// Digimon isn't affected by opponent Digimon effects until the opponent's turn ends.
fn when_digivolving(ctx: &ActivationCtx) -> RunResult {
    let cands = ctx.all_digimons(Filter::any_digimon());
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&SUSPEND_GATE, |ctx| {
        let Some(target) = ctx.pick_digimon_prompt(Filter::any_digimon(), false, &SUSPEND_PICK)?
        else {
            return Ok(Outcome::Nothing);
        };
        let yours = effect_suspends_your_digimon(ctx, target.clone());
        Ok(Outcome::then_sequence(
            vec![Op::Suspend { iid: target }],
            move |ctx, applied| {
                if yours
                    && applied.took_effect(0)
                    && let Some(me) = ctx.self_iid.clone()
                {
                    return Ok(Outcome::Sequence(vec![Op::GrantImmunity {
                        targets: vec![me],
                        immunity: Immunity::OpponentDigimonEffects,
                        duration: until_their_turn_end(ctx),
                    }]));
                }
                Ok(Outcome::Nothing)
            },
        ))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// inherited `[Your Turn][Once Per Turn]` `When::WhenAttacking`: when the host attacks an opponent's
/// Digimon, it may unsuspend.
fn inherited_may_unsuspend(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "When this Digimon attacks your opponent's Digimon" — only a Digimon target counts.
    let Event::Attacking {
        target: AttackTarget::Digimon(_),
        ..
    } = &ctx.event
    else {
        return Ok(Outcome::Nothing);
    };
    if !ctx.activation_gate(&UNSUSPEND_GATE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX7-034",
    name: "グランゲイルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[
        crate::TypeTrait::BIRD_DRAGON,
        crate::TypeTrait::VORTEX_WARRIORS,
        crate::TypeTrait::LIBERATOR,
    ],
    properties: &[Property::Vortex],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] You may suspend 1 Digimon. If this effect suspended your Digimon, this Digimon isn't affected by the effects of your opponent's Digimon until the end of their turn.",
                "【進化時】デジモン1体をレストできる。この効果で自分のデジモンがレストしたなら、相手のターン終了まで、このデジモンは相手のデジモンの効果を受けない。",
                "【進化時】1隻數碼寶貝可以休息。若我方數碼寶貝因此效果休息，在對方回合結束前，此數碼寶貝不受對方數碼寶貝的效果影響。",
                "【进化时】可以将1只数码宝贝转换为休息状态。若通过此效果将我方的数码宝贝转换为休息状态，则直到对方的回合结束为止，此数码宝贝不受到对方数码宝贝的效果影响。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn] [Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn] [Once Per Turn] When this Digimon attacks your opponent's Digimon, this Digimon may unsuspend.",
                "【自分のターン】[ターンに1回]このデジモンが相手のデジモンにアタックしたとき、このデジモンをアクティブにできる。",
                "【我方回合】［每回合1次］此數碼寶貝攻擊對方的數碼寶貝時，此數碼寶貝可置為活動狀態。",
                "【我方的回合】[每回合1次]当此数码宝贝攻击对方的数码宝贝时，可以将此数码宝贝转换为活跃状态。",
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
                run: |ctx| when_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_may_unsuspend(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static MINE: CardDef = CardDef {
        number: "T-MINE",
        name: "Minemon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static NO_SUSPEND: CardDef = CardDef {
        number: "T-NOSUS",
        name: "Nosusmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(|_| {
                vec![Modifier::Restrict(Restriction::Suspend)]
            }),
        }],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 60;
        g
    }

    /// A green Lv.4 for GrandGalemon to digivolve off.
    static GREEN4: CardDef = CardDef {
        number: "T-G4",
        name: "Green4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    /// Digivolve p0's green Lv.4 (iid 1) into GrandGalemon; `script` answers the
    /// `[When Digivolving]` suspend clause.
    fn digivolve_into_grandgalemon(with_own_ally: bool, script: &[Answer]) -> (Game, Registry) {
        let reg = Registry::new(vec![&CARD, &MINE, &FOE, &NO_SUSPEND, &GREEN4]);
        let mut g = base_game();
        g.memory = 8;
        g.players[0].battle.push(inst(1, &["T-G4"], false));
        if with_own_ally {
            g.players[0].battle.push(inst(2, &["T-MINE"], false));
        } else {
            g.players[1].battle.push(inst(2, &["T-FOE"], false));
        }
        g.players[0].hand = vec!["EX7-034".into()];
        g.players[0].deck = vec!["T-MINE".into()]; // §8-1-3 digivolve draw
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            script,
        );
        (e.committed().clone(), reg)
    }

    // [When Digivolving]: suspending YOUR Digimon → self gains OpponentDigimonEffects immunity.
    #[test]
    fn suspending_your_digimon_grants_self_immunity() {
        let (c, reg) = digivolve_into_grandgalemon(
            true,
            &[Answer::Optional(Some(Box::new(Answer::Iids(vec![2]))))],
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .expect("the ally is still there")
                .suspended,
            "the effect suspended your Digimon"
        );
        assert!(
            crate::collect_modifiers(&c, &reg, 1)
                .iter()
                .any(|m| matches!(m, Modifier::Immune(Immunity::OpponentDigimonEffects))),
            "self is unaffected by the opponent's Digimon effects"
        );
    }

    // [When Digivolving]: suspending the OPPONENT's Digimon → NO immunity.
    #[test]
    fn suspending_opponent_grants_no_immunity() {
        let (c, reg) = digivolve_into_grandgalemon(
            false,
            &[Answer::Optional(Some(Box::new(Answer::Iids(vec![2]))))],
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .expect("the foe is still there")
                .suspended
        );
        assert!(
            !crate::collect_modifiers(&c, &reg, 1)
                .iter()
                .any(|m| matches!(m, Modifier::Immune(Immunity::OpponentDigimonEffects))),
            "the clause only pays out when it suspended YOUR Digimon"
        );
    }

    #[test]
    fn a_barred_own_suspend_grants_no_immunity() {
        let reg = Registry::new(vec![&CARD, &MINE, &FOE, &NO_SUSPEND, &GREEN4]);
        let mut g = base_game();
        g.memory = 8;
        g.players[0].battle.push(inst(1, &["T-G4"], false));
        g.players[0].battle.push(inst(2, &["T-NOSUS"], false));
        g.players[0].hand = vec!["EX7-034".into()];
        g.players[0].deck = vec!["T-MINE".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Optional(Some(Box::new(Answer::Iids(vec![2]))))],
        );
        assert!(
            !crate::collect_modifiers(e.committed(), &reg, 1)
                .iter()
                .any(|m| matches!(m, Modifier::Immune(Immunity::OpponentDigimonEffects))),
            "a barred suspend grants no immunity"
        );
    }

    /// The inherited box's board: GrandGalemon buried under a carrier that attacks `target`.
    fn attack_with_carrier(target: crate::AttackTarget, script: &[Answer]) -> Game {
        let reg = Registry::new(vec![&CARD, &MINE, &FOE, &GREEN4]);
        let mut g = base_game();
        g.players[0]
            .battle
            .push(inst(1, &["EX7-034", "T-G4"], false));
        let mut foe = inst(2, &["T-FOE"], true); // suspended → a legal attack target
        foe.entered_turn = 0;
        g.players[1].battle.push(foe);
        g.players[1].security = vec!["T-FOE".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target,
            },
            script,
        );
        e.committed().clone()
    }

    // Inherited [Your Turn]: attacking an opponent's DIGIMON offers to unsuspend the host, so the
    // carrier ends the attack unsuspended despite having suspended to declare it.
    #[test]
    fn inherited_unsuspends_when_attacking_opponent_digimon() {
        let c = attack_with_carrier(crate::AttackTargetData::Digimon(2), &[Answer::Bool(true)]);
        let carrier = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("the carrier survived (4000 vs 2000)");
        assert!(!carrier.suspended, "the inherited box unsuspended it");
    }

    // Inherited: attacking the PLAYER (not a Digimon) does NOT offer the unsuspend.
    #[test]
    fn inherited_no_unsuspend_when_attacking_player() {
        let c = attack_with_carrier(crate::AttackTargetData::Player, &[]);
        let carrier = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("the carrier is still there");
        assert!(carrier.suspended, "it stays suspended from the declaration");
    }
}
