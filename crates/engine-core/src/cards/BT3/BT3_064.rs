//! BT3-064 TiaLudomon（ティアルドモン） — Black Digimon, Lv.4, DP 4000, play cost 4, Champion, [Armor][Legend-Arms],
//! Data.
//! Digivolve: Black Lv.3: Cost 2.
//! Effect: (none)
//! Inherited: [When Attacking] If this Digimon is level 7, trigger ＜De-Digivolve 1＞ on 1 of your
//!            opponent's Digimon. (Trash a card from the top of one of your opponent's Digimon. If it
//!            has no digivolution cards, or becomes a level 3 Digimon, you can't trash any more
//!            cards.)
//! Security: (none)
//!
//! References: §16-12.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt3_064::DEDIGIVOLVE_PICK;

fn inherited_when_attacking(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "If this Digimon is level 7" — the carrier's active-top printed level.
    if top_card_def(ctx.game, ctx.registry, me).map_or(CardNumber::ABSENT, |d| d.effective_level())
        != 7
    {
        return Ok(Outcome::Nothing);
    }
    let Some(t) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIGIVOLVE_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::DeDigivolve { iid: t, max: 1 }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT3-064",
    name: "ティアルドモン",
    card_type: CardType::Digimon,
    form: Form::Champion,
    colors: &[Color::Black],
    attribute: Attribute::Data,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(3),
        cost: 2,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::ARMOR, crate::TypeTrait::LEGEND_ARMS],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[When Attacking]",
            "【アタック時】",
            "【攻擊時】",
            "【攻击时】",
        )),
        text: PromptText::new(
            "[When Attacking] If this Digimon is level 7, trigger ＜De-Digivolve 1＞ on 1 of your opponent's Digimon. (Trash a card from the top of one of your opponent's Digimon. If it has no digivolution cards, or becomes a level 3 Digimon, you can't trash any more cards.)",
            "【アタック時】このデジモンがLv.7のとき、相手のデジモン1体を≪退化1≫（相手のデジモンに重ねられたカードを、上から1枚破棄する。進化元がなくなるか、Lv.3のデジモンになったらそれ以上破棄できない）する。",
            "【攻擊時】此數碼寶貝Lv.7時，將對方1隻數碼寶貝《退化1》（從最上面開始廢除1張對方疊在數碼寶貝上的卡片。若進化元消失，或成為Lv.3的數碼寶貝就無法再廢除）。",
            "【攻击时】当此数码宝贝为Lv.7时，将对方的1只数码宝贝《退化1》（丢弃重叠在对方数码宝贝最上方的1张卡牌。若已无任何进化源，或数码宝贝达到Lv.3则不再丢弃）。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| inherited_when_attacking(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.7 carrier that sits OVER TiaLudomon (so its inherited box is live), and a Lv.4 one for
    // the negative case.
    static LV7: CardDef = CardDef {
        number: "T-LV7",
        name: "Bigboss",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(7),
        dp: CardNumber::new(14000),
        play_cost: CardNumber::new(14),
        ..CardDef::EMPTY
    };
    // A Lv.4/Lv.5 opponent stack to ＜De-Digivolve＞ (it has a digivolution card to trash). This is a
    // BYSTANDER, not the attack target, so the §14 battle never deletes it — the test isolates the
    // de-digivolve from the battle outcome.
    static OPP_TOP: CardDef = CardDef {
        number: "T-OPPTOP",
        name: "Opptopmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static OPP_UNDER: CardDef = CardDef {
        number: "T-OPPUND",
        name: "Oppundermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A weak, SUSPENDED decoy: the legal §11-2-7-1 attack target (deleted in battle — irrelevant).
    static DECOY: CardDef = CardDef {
        number: "T-DECOY",
        name: "Decoymon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // Inherited [When Attacking]: a Lv.7 carrier (TiaLudomon underneath) ＜De-Digivolve 1＞s a chosen
    // opponent Digimon (the bystander iid 10), trashing its top digivolution card. The attack hits a
    // SEPARATE suspended decoy (iid 5), so the bystander survives to be inspected.
    #[test]
    fn dedigivolves_when_carrier_is_level7() {
        let reg = Registry::new(vec![&CARD, &LV7, &OPP_TOP, &OPP_UNDER, &DECOY]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 20;
        // Attacker stack: [TiaLudomon(inherited), LV7(top)] → effective level 7.
        g.players[0]
            .battle
            .push(inst(1, &["BT3-064", "T-LV7"], false));
        g.players[1].battle.push(inst(5, &["T-DECOY"], true)); // attack target (suspended)
        g.players[1]
            .battle
            .push(inst(10, &["T-OPPUND", "T-OPPTOP"], false)); // de-digivolve target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(5),
        });
        while r == StepResult::AwaitDecision {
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
        let opp = e.committed().players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .cloned();
        assert_eq!(
            opp.map(|i| i.stack_top().cloned()),
            Some(Some("T-OPPUND".to_string())),
            "top digivolution card was trashed → now the Lv.4 under-card is the top"
        );
    }

    // Negative: a Lv.4 carrier never fires the box, so the bystander's stack is untouched.
    #[test]
    fn no_dedigivolve_when_not_level7() {
        let reg = Registry::new(vec![&CARD, &OPP_TOP, &OPP_UNDER, &DECOY]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 20;
        // Attacker: TiaLudomon as its own top (Lv.4) — not level 7.
        g.players[0].battle.push(inst(1, &["BT3-064"], false));
        g.players[1].battle.push(inst(5, &["T-DECOY"], true)); // attack target
        g.players[1]
            .battle
            .push(inst(10, &["T-OPPUND", "T-OPPTOP"], false)); // bystander
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(5),
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(true));
        }
        let opp = e.committed().players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .cloned();
        assert_eq!(
            opp.map(|i| i.stack().len()),
            Some(2),
            "Lv.4 carrier → no ＜De-Digivolve＞, the bystander's stack is intact"
        );
    }
}
