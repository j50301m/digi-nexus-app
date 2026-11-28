//! BT11-058 HerculesKabuterimon (X Antibody)（ヘラクルカブテリモンX抗体） — Green Digimon, Lv.6, DP 12000, play cost 12, Mega,
//! [Insectoid]/[X Antibody], Vaccine.
//! Digivolve: Green Lv.5: Cost 4.
//! Effect: [Special Digivolution Condition] [Digivolve] 1 from [HerculesKabuterimon]
//!         ＜Security Attack +1＞ (This Digimon checks 1 additional security card.)
//!         [When Digivolving] If this Digimon has [HerculesKabuterimon] or [X Antibody] in its
//!           digivolution cards, return 1 of your opponent's suspended Digimon to the bottom of its
//!           owner's deck.
//! Inherited: (none)
//! Security: (none)
//!
//! - effect[0] `[When Digivolving]`: gated on a card NAMED [HerculesKabuterimon] OR [X Antibody]
//!   being among this Digimon's digivolution cards (a NAME match — Q1829 idiom from BT9, the trait
//!   does NOT count). If so, return 1 of your opponent's SUSPENDED Digimon to the bottom of its
//!   owner's deck (a labeled pick; mandatory-as-available — forced when one, skipped when none).
//!
//! References: §16-4, §2-3-1-2, §2-3-1-4.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt11_058::RETURN_PICK;

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "If this Digimon has [HerculesKabuterimon] or [X Antibody] in its digivolution cards" — a NAME
    // match (the [X Antibody] TRAIT does NOT satisfy "[X Antibody]" here).
    let qualifies =
        name_in_under_cards(
            ctx,
            me.clone(),
            &crate::card_query::catalog::bt11_058::NAME_EXACT_1,
        ) || name_in_under_cards(ctx, me, &crate::card_query::catalog::bt11_058::NAME_EXACT_2);
    if !qualifies {
        return Ok(Outcome::Nothing);
    }
    // "return 1 of your opponent's SUSPENDED Digimon to the bottom of its owner's deck."
    let Some(target) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().suspended(true),
        false,
        &RETURN_PICK,
    )?
    else {
        return Ok(Outcome::Nothing); // no suspended opponent Digimon → nothing
    };
    Ok(Outcome::Sequence(vec![Op::ReturnToDeckBottom {
        iid: target,
        top: false,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT11-058",
    name: "ヘラクルカブテリモンX抗体",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] 1 from [HerculesKabuterimon] (bare name).
        DigivolveReq {
            cost: 1,
            name_exact: Some("ヘラクルカブテリモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::INSECTOID, crate::TypeTrait::X_ANTIBODY],
    properties: &[Property::SecurityAttack(1)],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Digivolving]",
            "【進化時】",
            "【進化時】",
            "【进化时】",
        )),
        text: PromptText::new(
            "[When Digivolving] If this Digimon has [HerculesKabuterimon] or [X Antibody] in its digivolution cards, return 1 of your opponent's suspended Digimon to the bottom of its owner's deck.",
            "【進化時】このデジモンの進化元に「ヘラクルカブテリモン」か「X抗体」があるとき、レスト状態の相手のデジモン1体をデッキの下に戻す。",
            "【進化時】此數碼寶貝的進化元中有「力神比多獸」或「X抗體」時，將對方1隻休息狀態的數碼寶貝放回卡組下面。",
            "【进化时】当此数码宝贝的进化源中存在“力神比多兽”或“X抗体”时，将对方1只处于休息状态的数码宝贝放回到其卡组最下方。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_digivolving(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // a [HerculesKabuterimon] Lv.5 source (the special digivolve line + the under-card name gate).
    static HERC5: CardDef = CardDef {
        number: "T-H5",
        name: "ヘラクルカブテリモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    // a plain Green Lv.5 (printed line) with NO qualifying name under it.
    // Carries the [X-Antibody] TRAIT on purpose while its NAME matches neither bracket:
    // that is what makes the "gate stays shut" assertions below discriminate a name read
    // from a trait read (Q1827) instead of merely proving "nothing qualifying is here".
    static GREEN5: CardDef = CardDef {
        number: "T-G5",
        name: "Green5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::X_ANTIBODY],
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // ＜Security Attack +1＞ printed icon present.
    #[test]
    fn has_security_attack_keyword() {
        assert!(CARD.properties.contains(&Property::SecurityAttack(1)));
    }

    // [When Digivolving]: digivolving from a [HerculesKabuterimon] (which becomes an under-card) →
    // return 1 suspended opponent Digimon to the deck bottom.
    #[test]
    fn returns_suspended_opp_when_qualifying_undercard() {
        let reg = Registry::new(vec![&CARD, &HERC5, &FOE, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 30;
        // source = a HerculesKabuterimon (Lv.6 — the special line is `[Digivolve] 1 from
        // [HerculesKabuterimon]`, no level requirement). After digivolve it sits under as the
        // qualifying named under-card.
        g.players[0].battle.push(inst(1, &["T-H5"]));
        g.players[0].hand = vec!["BT11-058".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        // a SUSPENDED opponent Digimon.
        let mut foe = inst(10, &["T-FOE"]);
        foe.suspended = true;
        g.players[1].battle.push(foe);
        let opp_deck_before = g.players[1].deck.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "suspended opp returned"
        );
        assert_eq!(
            c.players[1].deck.len(),
            opp_deck_before + 1,
            "returned to the deck bottom"
        );
    }

    // No qualifying under-card ([HerculesKabuterimon]/[X Antibody] NAME) → the box is a no-op.
    #[test]
    fn no_return_without_qualifying_undercard() {
        let reg = Registry::new(vec![&CARD, &GREEN5, &FOE, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-G5"])); // plain green Lv.5, no qualifying name
        g.players[0].hand = vec!["BT11-058".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        let mut foe = inst(10, &["T-FOE"]);
        foe.suspended = true;
        g.players[1].battle.push(foe);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "no qualifying under-card → the suspended opp stays"
        );
    }

    #[test]
    fn special_digivolve_line_from_herculeskabuterimon() {
        assert_eq!(CARD.digivolve.len(), 2);
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("ヘラクルカブテリモン") && r.cost == 1)
        );
    }
}
