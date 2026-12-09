import { useEffect, useState } from 'react';
import { Link } from 'react-router-dom';
import { FolderGit2 } from 'lucide-react';

export default function RepoList() {
  const [repos, setRepos] = useState<string[]>([]);

  useEffect(() => {
    // For now, hardcode since you don't have index.json yet
    setRepos(['watagit']); 
    /* Later: fetch('http://localhost:8000/index.json').then(r=>r.json()).then(setRepos) */
  }, []);

  return (
    <div className="min-h-screen bg-white text-gray-900 p-6 max-w-3xl mx-auto">
      <h1 className="text-xl font-bold border-b pb-4 mb-4">Repositories</h1>
      <ul className="divide-y">
        {repos.map(name => (
          <li key={name}>
            <Link to={`/repo/${name}`} className="flex items-center gap-2 py-3 hover:bg-gray-50 px-2 rounded">
              <FolderGit2 size={16} className="text-gray-500" />
              <span className="font-medium text-blue-600">{name}</span>
            </Link>
          </li>
        ))}
      </ul>
    </div>
  );
}