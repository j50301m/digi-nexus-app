//! EX1-023 Elecmon（エレキモン） — Yellow Digimon, Lv.3, DP 2000, play cost 3, Rookie, [Mammal], Data.
//! Digivolve: Yellow Lv.2: Cost 0.
//! Effect: (none)
//! Inherited: [On Deletion] 1 of your opponent's Digimon gains ＜Security Attack -1＞ for the turn.
//!            (This Digimon checks 1 fewer security cards.)
//! Security: (none)
//!
//! Inherited `[On Deletion]` (`ActiveAt::Inherited`, `When::OnDeletion` — the self-trigger fired on
//! THIS card's own effects when the Digimon it sits under is deleted): a mandatory labeled pick of 1
//! of the deleted Digimon's controller's opponents, granting it `Kw::SecurityAttack(-1)` for the
//! turn (`Op::GrantKeyword`, ST3-15 idiom; §16-4 floors the actual check count at 0). Skip if the
//! opponent has no Digimon.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex1_023::SA_MINUS1_PROMPT;

fn on_deletion_security_attack_minus1(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SA_MINUS1_PROMPT)? {
            Some(iid) => Outcome::Sequence(vec![Op::GrantKeyword {
                targets: vec![iid],
                keyword: Kw::SecurityAttack(-1),
                duration: Duration::ThisTurn,
            }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "EX1-023",
    name: "エレキモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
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
    traits: &[crate::TypeTrait::MAMMAL],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[On Deletion]",
            "【消滅時】",
            "【消滅時】",
            "【消灭时】",
        )),
        text: PromptText::new(
            "[On Deletion] 1 of your opponent's Digimon gains ＜Security Attack -1＞ for the turn. (This Digimon checks 1 fewer security cards.)",
            "【消滅時】このターンの間、相手のデジモン1体に≪セキュリティアタック-1≫（このデジモンがチェックするセキュリティの枚数-1）を与える。",
            "【消滅時】此回合內，造成對方1隻數碼寶貝《安全區攻擊-1》（此數碼寶貝進行確認安全區的張數-1）。",
            "【消灭时】本回合中，给与对方的1只数码宝贝《安防攻击-1》（此数码宝贝判定安防卡牌的张数-1）效果。",
        ),
    }],
    effects: &[Effect::new(
        When::OnDeletion,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_deletion_security_attack_minus1(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A high-DP host so a small attack can delete it and fire the inherited [On Deletion].
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Attackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // Inherited [On Deletion]: p1's Digimon (with an EX1-023 digivolution card) is deleted in battle
    // on p0's turn → 1 of p1's OPPONENT (= p0's) Digimon gains ＜Security Attack -1＞ for the turn.
    #[test]
    fn on_deletion_grants_opponent_security_attack_minus1() {
        let reg = Registry::new(vec![&CARD, &HOST, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 0; // p0's turn
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 30;
        // p0's attacker (unsuspended) deletes p1's suspended 1000-DP host that carries EX1-023.
        let mut atk = inst(1, &["T-ATK"], false);
        atk.entered_turn = 0;
        g.players[0].battle.push(atk);
        g.players[1]
            .battle
            .push(inst(10, &["EX1-023", "T-HOST"], true));
        let mut e = Engine::new(g, &reg);
        // Attack the suspended host directly (deletes it → its inherited [On Deletion] fires).
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        while r == StepResult::AwaitDecision {
            r = match e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone()
            {
                // The deleted Digimon's controller is p1; its opponent is p0 → the only target is iid 1.
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the host was deleted"
        );
        // p0's attacker (iid 1) now carries a ＜Security Attack -1＞ buff for the turn.
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i
                    .buffs()
                    .iter()
                    .any(|b| b.kind == BuffKind::Keyword(Kw::SecurityAttack(-1)))),
            "the opponent's Digimon gained ＜Security Attack -1＞"
        );
    }
}
