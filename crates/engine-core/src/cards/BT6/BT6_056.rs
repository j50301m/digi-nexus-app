//! BT6-056 Chikurimon（チクリモン） — Black Digimon, Lv.3, DP 1000, play cost 3, Rookie, [Mine], Virus.
//! Digivolve: Black Lv.2: Cost 0.
//! Effect: (none)
//! Inherited: (none)
//! Security: [Security] At the end of the battle, trigger ＜De-Digivolve 1＞ on 1 of your opponent's
//!           Digimon. (Trash 1 card from the top of one of your opponent's Digimon. If it has no
//!           digivolution cards, or becomes a level 3 Digimon, you can't trash any more cards.)
//!
//! `[Security]` (`When::SecurityEndOfBattle`, M7): a mandatory labelled pick of 1 opponent Digimon →
//! ＜De-Digivolve 1＞ (`Op::DeDigivolve { max: 1 }`, the §16-12 op — trashes the top digivolution
//! card, stopping at a Lv.3-or-lower top / no digivolution cards). No eligible target ⇒ no-op.
//! Q1448: it activates at the end of the battle regardless of whether Chikurimon (a 1000-DP Security
//! Digimon) won or lost; Q1449: AFTER the §13-1-8-3 battle ends, before the next security check —
//! exactly when `Sim::security_check` runs `When::SecurityEndOfBattle` effects (M7).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt6_056::DEDIGIVOLVE_PICK;

fn security_dedigivolve(ctx: &Ctx) -> RunResult {
    let Some(target) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIGIVOLVE_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::DeDigivolve {
        iid: target,
        max: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT6-056",
    name: "チクリモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(2),
        cost: 0,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::MINE],
    effect_texts: &[EffectText {
        passive: &[],
        id: "security-box",
        registrations: &[0],
        section: EffectSection::Security,
        heading: Some(PromptText::new(
            "[Security]",
            "【セキュリティ】",
            "【安全區】",
            "【安防】",
        )),
        text: PromptText::new(
            "[Security] At the end of the battle, trigger ＜De-Digivolve 1＞ on 1 of your opponent's Digimon. (Trash 1 card from the top of one of your opponent's Digimon. If it has no digivolution cards, or becomes a level 3 Digimon, you can't trash any more cards.)",
            "【セキュリティ】バトル終了時、相手のデジモン1体を≪退化1≫（相手のデジモンに重ねられたカードを、上から1枚破棄する。進化元がなくなるか、Lv.3のデジモンになったらそれ以上破棄できない）する。",
            "【安全區】對戰結束時，將對方1隻數碼寶貝《退化1》（從最上面開始廢除1張對方疊在數碼寶貝上的卡片。若進化元消失，或成為Lv.3的數碼寶貝就無法再廢除）。",
            "【安防】当战斗结束时，将对方的1只数码宝贝《退化1》（丢弃重叠在对方数码宝贝最上方的1张卡牌。若已无任何进化源，或数码宝贝达到Lv.3则不再丢弃）。",
        ),
    }],
    effects: &[Effect::new(
        When::SecurityEndOfBattle,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Security,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| security_dedigivolve(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static LV3: CardDef = CardDef {
        number: "T-LV3",
        name: "Lv3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static LV4: CardDef = CardDef {
        number: "T-LV4",
        name: "Lv4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [Security]: p0's big attacker checks p1's lone security (Chikurimon). The defender (p1) ＜De-
    // Digivolve 1＞s a chosen opponent (p0's) Digimon — here a BYSTANDER (iid 20) so the attacker's
    // own security battle is isolated from the De-Digivolve target. The bystander's top digivolution
    // card is trashed.
    #[test]
    fn security_dedigivolves_an_opponent_digimon() {
        let reg = Registry::new(vec![&CARD, &LV3, &LV4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 30;
        // p0's attacker (8000) attacks the player; p0 also has a Lv.4-over-Lv.3 bystander to weaken.
        g.players[0].battle.push(inst(1, &["T-LV4"], false));
        g.players[0]
            .battle
            .push(inst(20, &["T-LV3", "T-LV4"], false)); // De-Digivolve target
        g.players[1].security = vec!["BT6-056".into()]; // p1's lone security = Chikurimon
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                // The defender (p1) is the chooser of the De-Digivolve target (one of p1's opponent =
                // p0's Digimon). Pick the bystander iid 20.
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&20) => {
                    e.answer_choice(Answer::Iids(vec![20]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // The bystander's top digivolution card (T-LV4) was trashed → it is now the Lv.3 base.
        let t = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 20)
            .expect("bystander");
        assert_eq!(
            t.stack_top().map(String::as_str),
            Some("T-LV3"),
            "the top digivolution card was de-digivolved away"
        );
    }

    // BUG 7 (display): Chikurimon's `[Security]` is a `When::SecurityEndOfBattle` effect — its
    // `ClientEvent::EffectActivated` MUST carry the Security timing (not `None`, and not silently a
    // mis-tagged `When::Security`). The fix is two-part: `run_security_effect` passes the real
    // `when_filter` (= `SecurityEndOfBattle`) to `push_effect_activated`, and
    // `EffectTiming::from_when` maps `SecurityEndOfBattle` → `Security`. Revert EITHER part (pass a
    // hardcoded `When::Security`, OR drop the `from_when` arm so `SecurityEndOfBattle` → `None`) and
    // the assertion on `timing == Some(Security)` fails (the `from_when` revert makes it `None`).
    #[test]
    fn security_end_of_battle_effect_activated_carries_security_timing() {
        let reg = Registry::new(vec![&CARD, &LV3, &LV4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-LV4"], false)); // attacker
        g.players[0]
            .battle
            .push(inst(20, &["T-LV3", "T-LV4"], false)); // De-Digivolve target
        g.players[1].security = vec!["BT6-056".into()]; // p1's lone security = Chikurimon
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&20) => {
                    e.answer_choice(Answer::Iids(vec![20]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        // The final run's event log must contain Chikurimon's `[Security]` activation, tagged with
        // the Security timing.
        let tagged = e.events().iter().any(|ev| {
            matches!(
                ev,
                ClientEvent::EffectActivated {
                    source,
                    timing: Some(EffectTiming::Security),
                    ..
                } if source.card.as_deref() == Some("BT6-056")
            )
        });
        assert!(
            tagged,
            "the When::SecurityEndOfBattle [Security] activation carries Some(EffectTiming::Security); events: {:?}",
            e.events()
        );
    }
}
