//! Independently implemented mathematical interpretation, not the wire evaluator.
use super::*;
use num_bigint::BigInt;
use serde_json::Value;

#[derive(Clone, Debug)]
enum Expr { Literal(u16), Input, Binary(String,Box<Expr>,Box<Expr>), Select(Box<Pred>,Box<Expr>,Box<Expr>) }
#[derive(Clone, Debug)]
struct Pred(String, Expr, Expr);
impl Expr {
    fn parse(value: &Value) -> Result<Self> {
        if value == "k" { return Ok(Self::Input); }
        if let Some(n) = value.as_u64().filter(|n| *n <= u16::MAX as u64) { return Ok(Self::Literal(n as u16)); }
        let a = value.as_array().ok_or(trame_jobs::Error::Invalid("expectation expression"))?;
        let op = a.first().and_then(Value::as_str).ok_or(trame_jobs::Error::Invalid("expectation operator"))?;
        if op == "if" && a.len() == 4 {
            let p = a[1].as_array().ok_or(trame_jobs::Error::Invalid("expectation predicate"))?;
            require(p.len() == 3, "predicate arity")?;
            let cmp = p[0].as_str().ok_or(trame_jobs::Error::Invalid("predicate operator"))?;
            require(["le","lt","eq"].contains(&cmp), "predicate operator")?;
            return Ok(Self::Select(Box::new(Pred(cmp.into(),Self::parse(&p[1])?,Self::parse(&p[2])?)),Box::new(Self::parse(&a[2])?),Box::new(Self::parse(&a[3])?)));
        }
        require(a.len() == 3 && ["add","sub","mul"].contains(&op), "expression operator or arity")?;
        Ok(Self::Binary(op.into(),Box::new(Self::parse(&a[1])?),Box::new(Self::parse(&a[2])?)))
    }
    fn eval(&self,k:u16)->BigInt {
        match self {
            Self::Literal(n)=>BigInt::from(*n), Self::Input=>BigInt::from(k),
            Self::Binary(op,a,b)=> { let (a,b)=(a.eval(k),b.eval(k)); match op.as_str() { "add"=>a+b,"sub"=>a-b,_=>a*b } },
            Self::Select(p,a,b)=> { let (x,y)=(p.1.eval(k),p.2.eval(k)); let condition=match p.0.as_str(){"le"=>x<=y,"lt"=>x<y,_=>x==y}; if condition {a.eval(k)}else{b.eval(k)} }
        }
    }
}

#[derive(Clone, Debug)]
pub struct Expectation { outputs: [Expr;3], max_ticks:u8 }
impl Expectation {
    pub fn from_contract(contract:&Contract)->Result<Self> {
        // Wire owns transport validation. Evaluation below does not call its semantics.
        trame_wire::parse_record(Kind::Contract,&serde_json::to_vec(contract)?)?;
        Ok(Self { outputs:[Expr::parse(&contract.outputs[0])?,Expr::parse(&contract.outputs[1])?,Expr::parse(&contract.outputs[2])?],max_ticks:contract.max_ticks })
    }
    pub fn evaluate(&self,k:u16)->Result<[u16;3]> {
        let mut output=[0;3];
        for (i,e) in self.outputs.iter().enumerate(){
            output[i]=u16::try_from(e.eval(k)).map_err(|_|trame_jobs::Error::Invalid("contract result outside u16"))?;
        }
        Ok(output)
    }
    pub fn max_ticks(&self)->u8 {self.max_ticks}
}
pub fn validate_total(contract:&Contract)->Result<()> {
    let e=Expectation::from_contract(contract)?;
    for k in 0..=u16::MAX {e.evaluate(k)?;}
    Ok(())
}

#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(deny_unknown_fields,rename_all="camelCase")]
pub struct ChallengeWitness { pub k:u16,pub outputs:[u16;3],pub max_ticks:u8 }
pub fn validate_challenge(contract:&Contract,challenge:&Challenge)->Result<()> {
    require(challenge.actor=="critic" && ["/outputs","/maxTicks"].contains(&challenge.claim.as_str()) && challenge.method=="expectation" && !challenge.finding.trim().is_empty(),"challenge method or evidence")?;
    let w:ChallengeWitness=serde_json::from_value(trame_wire::parse_attachment(challenge.witness.as_bytes())?)?;
    let e=Expectation::from_contract(contract)?;
    require(w.outputs==e.evaluate(w.k)? && w.max_ticks==e.max_ticks(),"challenge expectation mismatch")
}

#[derive(Clone,Debug,Eq,PartialEq)]
pub enum Disagreement {
    Outputs { k:u16,expected:[u16;3],observed:[u16;3] },
    Ticks { expected:u8,observed:u8 },
}
/// Alignment calls this only after both blinded replies are durably sealed.
/// Exact bound equality is intentional: a relaxed promise must be detected.
pub fn compare_contracts(independent:&Contract,other:&Contract)->Result<Option<Disagreement>> {
    let a=Expectation::from_contract(independent)?;
    let b=Expectation::from_contract(other)?;
    if a.max_ticks()!=b.max_ticks(){ return Ok(Some(Disagreement::Ticks{expected:a.max_ticks(),observed:b.max_ticks()})); }
    for k in 0..=u16::MAX {
        let (expected,observed)=(a.evaluate(k)?,b.evaluate(k)?);
        if expected!=observed{return Ok(Some(Disagreement::Outputs{k,expected,observed}));}
    }
    Ok(None)
}
