//! BT11-039 Centarumon（ケンタルモン） — Yellow Digimon, Lv.4, DP 5000, play cost 5, Champion, [Beastkin], Data.
//! Digivolve: Yellow Lv.3: Cost 2.
//! Effect: [When Digivolving] You may place 1 of your other yellow Digimon on top of your security
//!           stack face down.
//! Inherited: (none)
//! Security: (none)
//!
//! References: §4-7-8.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt11_039::PLACE_GATE;
use crate::decision::prompt::catalog::bt11_039::PLACE_PICK;

fn when_digivolving(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "1 of your OTHER yellow Digimon" — your field Digimon (effective yellow), excluding self.
    let cands: Vec<Iid> = ctx.game.legal(
        ctx.registry,
        &Filter::your_digimon()
            .color(Color::Yellow)
            .exclude(Some(me)),
        ctx.controller,
    );
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLACE_GATE, |ctx| {
        let Some(iid) = ctx
            .pick_from_iids_prompt(cands, 1, 1, &PLACE_PICK)?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::FieldToSecurity {
            iid,
            top: true,
            face_up: false,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT11-039",
    name: "ケンタルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::BEASTKIN],
    effect_texts: &[EffectText {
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
            "[When Digivolving] You may place 1 of your other yellow Digimon on top of your security stack face down.",
            "【進化時】他の黄の自分のデジモン1体をセキュリティの上に裏向きで置ける。",
            "【進化時】可將我方1隻其他黃色的數碼寶貝背面朝上放置在安全區上。",
            "【进化时】可以将我方的另1只黄色数码宝贝正面朝下置于安防区最上方。",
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

    static Y3: CardDef = CardDef {
        number: "T-Y3",
        name: "Yellow3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // Another yellow Digimon on the field (the place candidate).
    static YALLY: CardDef = CardDef {
        number: "T-YALLY",
        name: "Yallymon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving]: place 1 other yellow Digimon face down on the controller's own security top.
    #[test]
    fn places_other_yellow_on_own_security_face_down() {
        let reg = Registry::new(vec![&CARD, &Y3, &YALLY]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-Y3"])); // the source to digivolve Centarumon onto
        g.players[0].battle.push(inst(2, &["T-YALLY"])); // the other yellow Digimon
        g.players[0].hand = vec!["BT11-039".into()];
        let before_sec = g.players[0].security.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the other yellow Digimon left the field"
        );
        assert_eq!(
            c.players[0].security.len(),
            before_sec + 1,
            "1 card placed on the controller's security"
        );
        assert_eq!(
            (c.players[0].security.last()).map(|s| (s.card.number().clone(), s.faceup)),
            (Some(&SecCard::down(("T-YALLY".to_string()).into())))
                .map(|s| (s.card.number().clone(), s.faceup)),
            "face down on the controller's OWN security top"
        );
    }

    // No other yellow Digimon → the gate isn't offered (self alone doesn't count — "other").
    #[test]
    fn no_other_yellow_no_gate() {
        let reg = Registry::new(vec![&CARD, &Y3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-Y3"]));
        g.players[0].hand = vec!["BT11-039".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut gates = 0;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            if matches!(e.decision().expect("d").kind, DecisionKind::YesNo) {
                gates += 1;
            }
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(gates, 0, "no other yellow Digimon → no place gate");
    }
}
