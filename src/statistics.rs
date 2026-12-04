//! Descriptive statistics for an explicitly supplied unweighted school series.
#[derive(Debug,PartialEq)]
pub struct Summary{pub count:usize,pub mean:f64,pub median:f64,pub range:f64}
pub fn summarize(values:&[f64])->Result<Summary,String>{
 if values.is_empty()||values.len()>10_000||values.iter().any(|n|!n.is_finite()||n.abs()>1e12){return Err("Utilise une série de 1 à 10 000 valeurs finies, de valeur absolue au plus 1 000 milliards.".into());}
 let mut sorted=values.to_vec();sorted.sort_by(f64::total_cmp);let count=sorted.len();let median=if count%2==0{sorted[count/2-1]/2.+sorted[count/2]/2.}else{sorted[count/2]};
 // Compensated summation limits ordinary floating-point accumulation error.
 let(mut sum,mut correction)=(0.,0.);for value in &sorted{let y=value-correction;let t=sum+y;correction=(t-sum)-y;sum=t;}
 Ok(Summary{count,mean:sum/count as f64,median,range:sorted[count-1]-sorted[0]})
}
#[cfg(test)]mod tests{use super::*;#[test]fn statistics_use_the_whole_unsorted_series(){let s=summarize(&[9.,2.,4.,3.]).unwrap();assert_eq!(s,Summary{count:4,mean:4.5,median:3.5,range:7.});assert_eq!(summarize(&[-2.,5.,1.]).unwrap().median,1.);assert!(summarize(&[]).is_err());assert!(summarize(&[f64::NAN]).is_err());}}
