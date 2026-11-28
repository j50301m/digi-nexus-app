//! BT23-009 Coachmon（コーチモン） — Digimon / Red / Lv.4 / DP 4000 / play 4 / Sup./Appmon / Game attr /
//!   [Training]/[Leviathan].
//! Digivolve: 赤 Lv.3から2; 全 並から2 (rainbow circle; no color restriction).
//! [Effect]
//!   [Your Turn] [Once Per Turn] When this Digimon gets linked, 1 of your Digimon gets +4000 DP
//!     for the turn.
//!   [Link DP] +3000 DP
//!   [Link Condition] ＜Link＞ [Appmon] trait: Cost 2 (Plug this card from the hand or battle area
//!     sideways into the specified Digimon in the battle area.)
//!   [Link Effect] [End of Your Turn] [Once Per Turn] This Digimon may attack a player.
//! Inherited: (none)
//! Security: (none)
//!
//! References: Q2137, Q4528, §16-16.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt23_009::DP_PICK;
use crate::decision::prompt::catalog::bt23_009::EOT_ATTACK_GATE;

/// `[Your Turn][OPT]` "when THIS Digimon gets linked": 1 of your Digimon gets +4000 DP for the turn.
fn when_linked_buff(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::Linked { ref members } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !members
        .iter()
        .any(|m| Some(m.host.clone()) == ctx.self_iid.clone())
    {
        return Ok(Outcome::Nothing);
    }
    let Some(target) = ctx.pick_digimon_prompt(Filter::your_digimon(), false, &DP_PICK)? else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid: target,
        delta: 4000,
        duration: Duration::ThisTurn,
    }]))
}

/// `[Link Effect] [End of Your Turn][OPT]`: the linked HOST may attack a player.
fn link_end_of_turn_attack_player(ctx: &ActivationCtx) -> RunResult {
    let Some(host) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // Pre-filter a host that can't possibly attack, so the gate is never a dead question:
    // suspended / summoning-sick (§7-1-2-1, not waived — ＜Rush＞ would waive it) / attack- or
    // suspend-restricted. The op executor re-validates full legality either way.
    let Some(inst) = ctx.game.instance(&host) else {
        return Ok(Outcome::Nothing);
    };
    if inst.suspended()
        || (inst.played_this_turn() && !ctx.has_keyword(&host, Property::Rush))
        || ctx.restricted(&host, Restriction::Attack)
        || ctx.restricted(&host, Restriction::AttackPlayers)
        || ctx.restricted(&host, Restriction::Suspend)
    {
        return Ok(Outcome::Nothing);
    }
    if !ctx.activation_gate(&EOT_ATTACK_GATE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::OptionalDigimonAttack {
        attacker: host,
        scope: OptionalAttackScope::Player,
        end_of_turn: true,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT23-009",
    name: "コーチモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        // Printed rainbow circle: any-color 並, cost 2. Form is a trait.
        DigivolveReq {
            traits: &["並"],
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::TRAINING, crate::TypeTrait::LEVIATHAN],
    attribute: Attribute::Game,
    form: Form::AppSuper,
    link: Some(LinkReq {
        min_level: None,
        traits: &["アプモン"],
        name: None,
        cost: 2,
        name_exact: None,
        in_text: None,
    }),
    link_dp: 3000,
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn] [Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn] [Once Per Turn] When this Digimon gets linked, 1 of your Digimon gets +4000 DP for the turn.",
                "【自分のターン】[ターンに1回]このデジモンがリンクしたとき、ターン終了まで、自分のデジモン1体をDP+4000。",
                "【我方回合】［每回合1次］此數碼寶貝連線時，在回合結束前，我方1隻數碼寶貝的DP值+4000。",
                "【我方的回合】[每回合1次]当此数码宝贝进行链接时，直到回合结束为止，我方1只数码宝贝的DP+4000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "link-1",
            registrations: &[1],
            section: EffectSection::Link,
            heading: Some(PromptText::new(
                "[End of Your Turn] [Once Per Turn]",
                "【自分のターン終了時】[ターンに1回]",
                "【我方回合結束時】［每回合1次］",
                "【我方的回合结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of Your Turn] [Once Per Turn] This Digimon may attack a player.",
                "【自分のターン終了時】[ターンに1回]このデジモンでプレイヤーにアタックできる。",
                "【我方回合結束時】［每回合1次］可以使用此數碼寶貝攻擊玩家。",
                "【我方的回合结束时】[每回合1次]可以用此数码宝贝攻击玩家。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::AnyLinked,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| when_linked_buff(ctx),
            },
        ),
        Effect::new(
            When::EndOfTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Link,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| link_end_of_turn_attack_player(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // An [Appmon] link card in hand — it CARRIES a ＜Link＞ box whose host condition Coachmon
    // ([Appmon] trait) satisfies.
    static LINKER: CardDef = CardDef {
        number: "T-LNK",
        name: "Linkermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[],
        form: Form::AppStandard,
        link: Some(LinkReq {
            min_level: None,
            traits: &["アプモン"],
            name: None,
            cost: 0,
            name_exact: None,
            in_text: None,
        }),
        link_dp: 1000,
        ..CardDef::EMPTY
    };
    // An [Appmon] host for Coachmon-as-a-LINK-CARD (the [Link Effect] test).
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        traits: &[],
        form: Form::AppStandard,
        ..CardDef::EMPTY
    };
    static SEC: CardDef = CardDef {
        number: "T-SEC",
        name: "Secmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn static_identity() {
        // `Game` is the attribute cell — §2-3-2: the attribute cell IS a trait, so it reaches `base_traits`, and no variant types it, so it is in `traits`.
        assert_eq!(CARD.attribute.as_trait(), ["ゲーム"]);
        assert!(test_base_traits(&CARD).any(|t| t == "ゲーム"));
        assert_eq!(
            CARD.link.as_ref().map(|l| (l.traits, l.cost)),
            Some((&["アプモン"][..], 2))
        );
        assert_eq!(CARD.link_dp, 3000);
        assert_eq!(
            CARD.digivolve.len(),
            2,
            "includes the printed rainbow form route"
        );
    }

    // [Your Turn][OPT]: a card linked INTO Coachmon → 1 of your Digimon gets +4000 DP.
    #[test]
    fn gets_linked_buffs_a_digimon() {
        let reg = Registry::new(vec![&CARD, &LINKER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT23-009"])); // Coachmon (the host-to-be)
        g.players[0].hand = vec!["T-LNK".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Link {
            player: 0,
            source: LinkSource::Hand(0),
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])), // buff Coachmon
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        // 4000 (Coachmon) + 1000 (the linker's [Link DP]) + 4000 (the buff) = 9000.
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            9000,
            "Coachmon got +4000 for the turn on getting linked (plus the link DP)"
        );
    }

    // [Link Effect]: at the end of your turn, the HOST carrying Coachmon may attack a PLAYER.
    #[test]
    fn link_end_of_turn_attacks_a_player() {
        let reg = Registry::new(vec![&CARD, &HOST, &SEC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 2;
        g.next_iid = 30;
        let mut host = inst(1, &["T-HOST"]);
        host.links_mut().push("BT23-009".into());
        g.players[0].battle.push(host);
        g.players[1].security = vec!["T-SEC".into()]; // weak — the host survives the check
        g.players[1].deck = vec!["T-SEC".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true)); // accept the labeled end-of-turn attack gate
        }
        let c = e.committed();
        assert_eq!(
            c.players[1].security.len(),
            0,
            "the end-of-turn attack checked security"
        );
        assert_eq!(c.turn, 1, "the turn then handed over");
    }

    // Summoning sickness is NOT waived: a host played this turn offers nothing at all.
    #[test]
    fn link_end_of_turn_respects_summoning_sickness() {
        let reg = Registry::new(vec![&CARD, &HOST, &SEC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 2;
        g.next_iid = 30;
        let mut host = inst(1, &["T-HOST"]);
        host.links_mut().push("BT23-009".into());
        host.played_this_turn = true; // §7-1-2-1
        g.players[0].battle.push(host);
        g.players[1].security = vec!["T-SEC".into()];
        g.players[1].deck = vec!["T-SEC".into(); 3];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Pass),
            StepResult::Idle,
            "no dead gate is asked"
        );
        let c = e.committed();
        assert_eq!(c.players[1].security.len(), 1, "no attack happened");
        assert_eq!(c.turn, 1);
    }
}
