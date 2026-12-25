<?php $p=new PDO('sqlite::memory:'); foreach(['fetch','fetchAll','fetchColumn','fetchObject'] as $m){ $s=$p->prepare('SELECT 1'); $s->$m(); var_dump($s->errorCode(),$s->errorInfo()); }
$s=$p->prepare('SELECT 1'); try { $s->getColumnMeta(-1);} catch(Error $e){echo $e->getMessage();} var_dump($s->errorCode()); var_dump($s->getColumnMeta(7),$s->errorCode()); 
